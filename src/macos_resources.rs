//! Startup-only resource root selection; uses native dialogs on the main thread
//! before starting the window event loop. No asset payload is opened/copied here.
use anyhow::{Context, Result};
use clannad_remake::{
    asset_data::onboarding::{self, ValidatedRoot},
    assets::CHAPTER_ART,
};
use std::{ffi::OsString, path::{Path, PathBuf}};

fn validate(path: &Path) -> Result<ValidatedRoot> {
    ValidatedRoot::check(path, CHAPTER_ART.iter().map(|art| art.bytes))
        .with_context(|| format!("资源目录不完整或无效：{}", path.display()))
}

fn notice(title: &str, message: &str, retry: bool) -> Result<bool> {
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
    let answer = std::panic::catch_unwind(|| {
        MessageDialog::new()
            .set_title(title)
            .set_description(message)
            .set_level(MessageLevel::Warning)
            .set_buttons(if retry { MessageButtons::OkCancel } else { MessageButtons::Ok })
            .show()
    }).map_err(|_| anyhow::anyhow!("无法打开资源目录提示，请使用 --resource-root"))?;
    Ok(!retry || answer == MessageDialogResult::Ok)
}

fn record_path() -> Result<PathBuf> {
    clannad_remake::persistence::save_directory()
        .map(|path| path.with_file_name("resource-root.json"))
}

/// Persist a request for the next normal launch to show the native picker.
/// Keep the old path record for the picker's initial location.
pub fn report_runtime_failure(error: &str) {
    let saved = record_path().and_then(|record|
        onboarding::mark_reselect(&record).context("无法记录资源目录恢复请求"));
    if let Err(ref failure) = saved {
        eprintln!("资源恢复请求：{failure:#}");
    }
    let guidance = if saved.is_ok() {
        "请检查本地资源目录或外置卷，下次启动时重新选择。"
    } else {
        "请检查本地资源目录或外置卷。若下次仍无法进入，请从终端使用 --reselect-resource-root。"
    };
    let message = format!("{error}\n{guidance}\n已尝试按正常退出规则保存可继续的进度。");
    if let Err(dialog_error) = notice("本地资源加载失败", &message, false) {
        eprintln!("无法显示资源加载失败提示：{dialog_error:#}");
    }
}

/// Returns false when the user cancels, allowing main() to exit cleanly before
/// loading the application. Explicit paths never silently fall back to a dialog.
pub fn select_and_configure(arguments: &[OsString]) -> Result<bool> {
    let reselect = arguments.iter().any(|arg| arg == "--reselect-resource-root");
    let explicit = onboarding::explicit_root(
        arguments, std::env::var_os("CLANNAD_RESOURCE_ROOT"),
    )?;
    if let Some(path) = explicit {
        validate(&path)?.activate()?;
        return Ok(true);
    }
    // Automated native tests must supply their root deliberately, never use
    // an existing user record or wait in an interactive folder dialog.
    anyhow::ensure!(
        !arguments.iter().any(|arg| arg == "--smoke-test"),
        "--smoke-test requires --resource-root or CLANNAD_RESOURCE_ROOT"
    );

    let record = record_path();
    let mut previous_error = None;
    let mut force_picker = reselect;
    if let Ok(record) = &record {
        match onboarding::reselect_required(record) {
            Ok(required) => force_picker |= required,
            Err(error) => {
                force_picker = true;
                previous_error = Some(error.to_string());
            }
        }
    }
    if force_picker && previous_error.is_none() {
        previous_error = Some("需要重新选择本地资源目录。".to_owned());
    }
    // New user-selected roots are deliberately preferred over a bundle
    // whose metadata may be sound but payload may have failed to decode.
    let mut initial: Option<PathBuf> = None;
    let mut remembered = None;
    if let Ok(record) = &record {
        match onboarding::read_record(record) {
            Ok(Some(preference)) => {
                initial = Some(preference.root.clone());
                remembered = Some(preference);
            }
            Ok(None) => {}
            Err(error) => previous_error = Some(error.to_string()),
        }
    }
    if !force_picker {
        if let Some(preference) = remembered.as_ref().filter(|p| p.preferred_over_bundle) {
            match validate(&preference.root) {
                Ok(root) => {
                    root.activate()?;
                    return Ok(true);
                }
                Err(error) => {
                    previous_error = Some(format!("{error:#}"));
                    force_picker = true;
                }
            }
        }
    }
    if !force_picker {
        match std::env::current_exe().and_then(|exe| onboarding::bundle_resources(&exe)) {
            Ok(Some(path)) => match validate(&path) {
                Ok(root) => {
                    root.activate()?;
                    // Technical startup evidence without exposing a local path.
                    eprintln!("MACOS_RESOURCE_ROOT_SOURCE=bundle");
                    return Ok(true);
                }
                Err(error) => previous_error = Some(format!("{error:#}")),
            },
            Ok(None) => {}
            Err(error) => previous_error = Some(error.to_string()),
        }
        if let Some(preference) = remembered {
            match validate(&preference.root) {
                Ok(root) => {
                    root.activate()?;
                    return Ok(true);
                }
                Err(error) => previous_error = Some(format!("{error:#}")),
            }
        }
    }
    const EXPLANATION: &str = "请选择与当前程序版本匹配、且获准使用的本地资源根目录（包含 assets 子目录）。这与原版音频目录不同。程序只检查文件路径和大小，不复制素材。";
    if let Some(error) = previous_error {
        eprintln!("资源目录检查：{error}");
        if !notice("资源目录不可用", &format!("{error}\n{EXPLANATION}"), true)? {
            return Ok(false);
        }
    } else if !notice("选择本地资源目录", EXPLANATION, true)? {
        return Ok(false);
    }

    loop {
        let selected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut picker = rfd::FileDialog::new()
                .set_title("请选择已有的本地资源目录")
                .set_can_create_directories(false);
            if let Some(path) = initial.as_ref().filter(|path| path.is_dir()) {
                picker = picker.set_directory(path);
            }
            picker.pick_folder()
        })).map_err(|_| anyhow::anyhow!("无法打开资源目录选择器，请使用 --resource-root"))?;
        let Some(path) = selected else {
            eprintln!("已取消资源目录选择。");
            return Ok(false);
        };
        match validate(&path) {
            Ok(root) => {
                let saved = match &record {
                    Ok(record) => onboarding::write_record(record, &root)
                        .and_then(|()| onboarding::clear_reselect(record))
                        .context("无法记住资源目录或清除恢复请求"),
                    Err(error) => Err(anyhow::anyhow!("{error:#}")),
                };
                if let Err(error) = saved {
                    eprintln!("无法记住资源目录：{error:#}");
                    notice("无法记住资源目录", &format!(
                        "{error:#}\n本次可继续，下次启动时需要重新选择。"
                    ), false)?;
                }
                root.activate()?;
                return Ok(true);
            }
            Err(error) => {
                eprintln!("资源目录检查失败：{error:#}");
                if !notice("资源目录无效", &format!(
                    "{error:#}\n请选择完整的本地资源目录，或取消退出。"
                ), true)? {
                    return Ok(false);
                }
                initial = Some(path);
            }
        }
    }
}
