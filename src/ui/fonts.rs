use super::settings_design::{color, rounded_all_corners};
use super::settings_input::SliderTarget;
use super::{Action, Button, DEFAULT_FAMILY, FontTarget, Frame, INK, MUTED, Signal, Ui};
use crate::fonts::{FontColor, FontFamily, PICKER_SAMPLES, TextMode, search_key};
use crate::render::Rect;
use std::time::Instant;
use winit::keyboard::{Key, NamedKey};

const VISIBLE_FONTS: usize = 5;
const OPTION_HEIGHT: f32 = 31.;
const FONT_SELECTOR: Rect = [248., 346., 365., 39.];
const FONT_EDITOR: Rect = [116., 279., 1048., 174.];

#[derive(Default)]
pub(super) struct Browser {
    query: String,
    preedit: String,
    caret_started: Option<Instant>,
    all: bool,
    matches: Vec<usize>,
}

impl Ui {
    pub fn set_available_fonts(&mut self, mut families: Vec<FontFamily>) {
        if !families.iter().any(|family| family.name == DEFAULT_FAMILY) {
            families.insert(0, DEFAULT_FAMILY.into());
        }
        self.available_fonts = families;
        let mut missing = false;
        for target in [FontTarget::Game, FontTarget::Japanese, FontTarget::Ui] {
            if !self
                .available_fonts
                .iter()
                .any(|family| family.name == self.font_preferences.family(target))
            {
                self.font_preferences.set(target, DEFAULT_FAMILY.into());
                missing = true;
            }
        }
        self.show_selected_fonts();
        if missing {
            self.notify("上次选择的字体不可用，已使用默认字体");
        }
    }

    pub(super) fn show_selected_fonts(&mut self) {
        self.font_dropdown = None;
        self.font_color_picker = None;
        self.font_dropdown_offset = 0;
        self.font_dropdown_focus = 0;
    }

    pub(super) fn toggle_font_dropdown(&mut self, target: FontTarget) {
        if self.font_dropdown == Some(target) {
            self.font_dropdown = None;
            return;
        }
        self.open_font_browser(target);
        if self.panel.focus.is_some() {
            self.focus_font_search();
        }
    }

    pub(super) fn open_font_browser(&mut self, target: FontTarget) {
        self.font_dropdown = Some(target);
        self.font_browser = Browser::default();
        let saved = self.font_preferences.family(target);
        self.font_browser.all = self
            .available_fonts
            .iter()
            .any(|f| f.name == saved && !f.missing[target.index()].is_empty());
        self.filter_fonts();
    }

    fn filter_fonts(&mut self) {
        let Some(target) = self.font_dropdown else {
            return;
        };
        let current = self.candidate_font().map(|f| f.name.clone());
        let query = search_key(&self.font_browser.query);
        self.font_browser.matches = self
            .available_fonts
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (self.font_browser.all || f.missing[target.index()].is_empty())
                    && f.search.contains(&query)
            })
            .map(|(index, _)| index)
            .collect();
        let recommended: &[&str] = match target {
            FontTarget::Game => &[
                DEFAULT_FAMILY,
                "Noto Serif CJK SC",
                "WenYue XinQingNianTi (Authorization Required)",
                "AR PL KaitiM GB",
                "FZFangSong-Z02",
            ],
            FontTarget::Japanese => &[
                "Noto Sans CJK JP",
                "Noto Serif CJK JP",
                "IPAexMincho",
                "IPAexGothic",
                DEFAULT_FAMILY,
            ],
            FontTarget::Ui => &[
                DEFAULT_FAMILY,
                "WenYue XinQingNianTi (Authorization Required)",
                "Noto Serif CJK SC",
                "AR PL UKai CN",
            ],
        };
        self.font_browser.matches.sort_by_key(|&i| {
            recommended
                .iter()
                .position(|&name| name == self.available_fonts[i].name)
                .unwrap_or(recommended.len())
        });
        let preferred = current
            .as_deref()
            .unwrap_or(self.font_preferences.family(target));
        self.font_dropdown_focus = self
            .font_browser
            .matches
            .iter()
            .position(|&i| self.available_fonts[i].name == preferred)
            .unwrap_or(0);
        self.font_dropdown_offset = self.font_dropdown_focus.min(
            self.font_browser
                .matches
                .len()
                .saturating_sub(VISIBLE_FONTS),
        );
    }

    pub(super) fn set_font_scope(&mut self, all: bool) {
        self.font_browser.all = all;
        self.filter_fonts();
    }

    fn candidate_font(&self) -> Option<&FontFamily> {
        self.font_browser
            .matches
            .get(self.font_dropdown_focus)
            .map(|&i| &self.available_fonts[i])
    }

    pub fn font_search_active(&self) -> bool {
        self.font_dropdown.is_some()
            && self.font_browser.caret_started.is_some()
            && self.panel.reset.is_none()
            && matches!(self.view, super::View::Fonts | super::View::Settings)
    }

    pub fn font_search_rect(&self) -> Option<Rect> {
        if !self.font_search_active() {
            return None;
        }
        self.buttons
            .iter()
            .find(|b| matches!(b.action, Action::FontSearch))
            .map(|b| b.rect)
    }

    pub(super) fn focus_font_search(&mut self) {
        self.font_browser.caret_started = Some(Instant::now());
    }

    pub fn blur_font_search(&mut self) {
        self.font_browser.caret_started = None;
        self.font_browser.preedit.clear();
    }

    pub fn font_search_preedit(&mut self, text: String) {
        if self.font_search_active() && self.font_browser.preedit != text {
            self.font_browser.preedit = text;
            self.focus_font_search();
        }
    }

    pub fn type_font_query(&mut self, text: &str) {
        if self.font_search_active() {
            self.focus_font_search();
            self.font_browser.preedit.clear();
            self.font_browser
                .query
                .extend(text.chars().filter(|c| !c.is_control()));
            self.filter_fonts();
        }
    }

    pub(super) fn hover_font_result(&mut self, pointer: (f32, f32)) {
        if self.font_dropdown.is_some() && self.menu.pointer_ready() {
            if let Some(Button {
                action: Action::SelectFont(_, name),
                ..
            }) = self
                .buttons
                .iter()
                .rev()
                .find(|b| super::contains(b.rect, pointer))
            {
                if let Some(index) = self
                    .font_browser
                    .matches
                    .iter()
                    .position(|&i| self.available_fonts[i].name == *name)
                {
                    self.font_dropdown_focus = index;
                }
            }
        }
    }

    pub(super) fn pointer_in_font_list(&self) -> bool {
        let point = self.menu.local_point(false, self.cursor);
        let top = 496. - 44. * self.settings_design.font_picker.value;
        super::contains([116., top, 546., 608. - top], point)
    }

    pub(super) fn scroll_font_dropdown(&mut self, delta: i32) {
        if self.font_dropdown.is_some() {
            self.font_dropdown_offset = self
                .font_dropdown_offset
                .saturating_add_signed(delta as isize)
                .min(
                    self.font_browser
                        .matches
                        .len()
                        .saturating_sub(VISIBLE_FONTS),
                );
        }
    }

    pub(super) fn font_dropdown_key(&mut self, key: &Key) -> Option<Signal> {
        let target = self.font_dropdown?;
        let last = self.font_browser.matches.len().saturating_sub(1);
        match key {
            Key::Named(NamedKey::Escape) => self.font_dropdown = None,
            Key::Named(NamedKey::Enter) => {
                if let Some(family) = self.candidate_font() {
                    self.select_font(target, family.name.clone());
                }
            }
            Key::Named(NamedKey::Backspace) if self.font_search_active() => {
                use unicode_segmentation::UnicodeSegmentation;
                if let Some((end, _)) = self.font_browser.query.grapheme_indices(true).next_back() {
                    self.font_browser.query.truncate(end);
                    self.focus_font_search();
                    self.filter_fonts();
                }
            }
            Key::Named(NamedKey::Space) => self.type_font_query(" "),
            Key::Character(text) => self.type_font_query(text),
            Key::Named(NamedKey::ArrowUp) => {
                self.font_dropdown_focus = self.font_dropdown_focus.saturating_sub(1)
            }
            Key::Named(NamedKey::ArrowDown) => {
                self.font_dropdown_focus = (self.font_dropdown_focus + 1).min(last)
            }
            Key::Named(NamedKey::Home) => self.font_dropdown_focus = 0,
            Key::Named(NamedKey::End) => self.font_dropdown_focus = last,
            Key::Named(NamedKey::PageUp) => {
                self.font_dropdown_focus = self.font_dropdown_focus.saturating_sub(VISIBLE_FONTS)
            }
            Key::Named(NamedKey::PageDown) => {
                self.font_dropdown_focus = (self.font_dropdown_focus + VISIBLE_FONTS).min(last)
            }
            _ => return None,
        }
        self.font_dropdown_offset = self.font_dropdown_offset.clamp(
            (self.font_dropdown_focus + 1).saturating_sub(VISIBLE_FONTS),
            self.font_dropdown_focus,
        );
        Some(Signal::None)
    }

    pub(super) fn select_font(&mut self, target: FontTarget, family: String) {
        if self.available_fonts.iter().any(|f| f.name == family) {
            self.font_preview_target = Some(target);
            self.font_preferences.set(target, family);
            self.font_dropdown = None;
            self.save_font_preferences();
        }
    }

    pub(super) fn save_font_preferences(&mut self) {
        if let Err(error) = self.font_preferences.save(&self.font_preferences_path) {
            self.notify(format!("字体已应用，但保存失败：{error}"));
        }
    }

    pub(super) fn draw_font_settings(&mut self, frame: &mut Frame) {
        let animated = !self.settings.no_window_animation;
        let open = self.font_dropdown.is_some();
        let (slide, _) = self
            .settings_design
            .font_picker
            .selection_sample(usize::from(open), animated);
        let selector = [
            FONT_SELECTOR[0],
            FONT_SELECTOR[1] - 23. * slide,
            FONT_SELECTOR[2],
            FONT_SELECTOR[3],
        ];
        let editor = [
            FONT_EDITOR[0],
            FONT_EDITOR[1] - 10. * slide,
            FONT_EDITOR[2],
            FONT_EDITOR[3] - 33. * slide,
        ];
        let selected = TextMode::ALL
            .iter()
            .position(|&mode| mode == self.settings.text_mode)
            .unwrap();
        let position = self
            .settings_design
            .subtitle_selection
            .selection_sample(selected, animated);
        frame.text(
            "text_mode_label",
            "字幕模式",
            [117., 242. - 6. * slide, 120., 30.],
            20.,
            INK,
        );
        self.draw_segmented_choices(
            frame,
            "text_mode",
            [230., 232. - 6. * slide, 934., 41.],
            TextMode::ALL.map(|mode| (mode.label(), Action::TextMode(mode))),
            selected,
            position,
        );

        rounded_all_corners(frame, editor, color([247, 254, 240], 0.22), 14., 0.);
        rounded_all_corners(frame, editor, color([64, 122, 91], 0.20), 14., 1.);
        frame.text(
            "font_target_label",
            "字体设置",
            [130., 298. - 13. * slide, 110., 30.],
            20.,
            INK,
        );
        let target = self.font_edit_target;
        let position = self
            .settings_design
            .font_selection
            .selection_sample(target.index(), animated);
        self.draw_segmented_choices(
            frame,
            "font_target",
            [248., 289. - 13. * slide, 462., 40.],
            [
                ("中文", Action::FontEditTarget(FontTarget::Game)),
                ("日文", Action::FontEditTarget(FontTarget::Japanese)),
                ("UI", Action::FontEditTarget(FontTarget::Ui)),
            ],
            target.index(),
            position,
        );

        let label = match target {
            FontTarget::Game => "中文字体",
            FontTarget::Japanese => "日文字体",
            FontTarget::Ui => "UI 字体",
        };
        frame.text(
            "font_family_label",
            label,
            [130., 355. - 23. * slide, 110., 30.],
            18.,
            INK,
        );
        let [x, y, w, h] = selector;
        rounded_all_corners(frame, selector, color([240, 249, 238], 0.60), h / 2., 0.);
        rounded_all_corners(frame, selector, color([74, 130, 99], 0.25), h / 2., 0.8);
        let (ink, _, lift) = self.settings_hover_style(selector);
        frame.text(
            format!("font_selector{}", target.index()),
            self.available_fonts
                .iter()
                .find(|f| f.name == self.font_preferences.family(target))
                .map_or(DEFAULT_FAMILY, |f| f.label.as_str()),
            [x + 14., y + 9. - lift, w - 53., 23.],
            16.,
            ink,
        );
        frame.text(
            "font_arrow",
            if self.font_dropdown == Some(target) {
                "▴"
            } else {
                "▾"
            },
            [x + w - 30., y + 8., 20., 26.],
            16.,
            ink,
        );
        self.buttons.push(Button {
            rect: selector,
            action: Action::FontDropdown(target),
        });
        for (index, (label, enabled, action)) in [
            (
                "粗体",
                self.font_preferences.bold(target),
                Action::FontStyle(target, false),
            ),
            (
                "描边",
                self.font_preferences.outline(target),
                Action::FontStyle(target, true),
            ),
            (
                "阴影",
                self.font_preferences.shadow(target),
                Action::FontShadow(target),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.labeled_settings_toggle(
                frame,
                &format!("font_effect{index}"),
                [815. + index as f32 * 115., 345. - 23. * slide, 108., 40.],
                label,
                enabled,
                action,
            );
        }
        for (index, kind) in [FontColor::Text, FontColor::Outline, FontColor::Shadow]
            .into_iter()
            .enumerate()
        {
            self.draw_font_color_control(frame, index, target, kind, slide);
        }
        if let Some(target) = self.font_dropdown {
            self.draw_font_browser(frame, target, slide);
        } else {
            self.draw_closed_preview(frame, slide);
        }
        if let Some(kind) = self.font_color_picker {
            self.draw_font_color_picker(frame, kind);
        }
    }

    fn draw_closed_preview(&self, frame: &mut Frame, slide: f32) {
        let (label, dialogue_mode) = match self.font_preview_target {
            Some(FontTarget::Game) => ("中文字体", Some(TextMode::Chinese)),
            Some(FontTarget::Japanese) => ("日文字体", Some(TextMode::Japanese)),
            Some(FontTarget::Ui) => ("UI 字体", None),
            None => (
                self.settings.text_mode.label(),
                Some(self.settings.text_mode),
            ),
        };
        frame.text(
            "font_preview_label",
            format!("文本效果预览 · {label}"),
            [116., 469. - 43. * slide, 1048., 27.],
            18.,
            MUTED,
        );
        if let Some(mode) = dialogue_mode {
            rounded_all_corners(
                frame,
                [116., 501. - 43. * slide, 1048., 110.],
                color([62, 98, 82], self.settings.window_opacity),
                8.,
                0.,
            );
            let mut blocks = super::text::language_blocks(
                "「你喜欢这所学校吗？」",
                "「この学校は、好きですか」",
                mode,
                [136., 0., 1008., 62.],
                27.,
                1,
            );
            let first_y = blocks[0].rect[1];
            let last = blocks.last().unwrap();
            let text_height = last.rect[1] + last.rect[3] - first_y;
            let speaker_y = 501. - 43. * slide + (110. - 31. - text_height) * 0.5;
            for block in &mut blocks {
                block.rect[1] += speaker_y + 31. - first_y;
            }
            frame.text(
                "font_preview_speaker",
                if mode.primary() == FontTarget::Japanese {
                    "女の子"
                } else {
                    "女孩"
                },
                [136., speaker_y, 1008., 27.],
                18.,
                [223, 235, 255, 255],
            );
            frame.text.last_mut().unwrap().font = mode.primary();
            super::text::draw_blocks(frame, "font_preview0", &blocks, None, [242, 246, 254, 255]);
        } else {
            rounded_all_corners(
                frame,
                [116., 501. - 43. * slide, 1048., 110.],
                color([229, 242, 232], 0.94),
                8.,
                0.,
            );
            frame.text(
                "font_preview1",
                "开始游戏　继续游戏　环境设置\n保存故事　返回　CLANNAD 123",
                [136., 518. - 43. * slide, 1008., 78.],
                26.,
                INK,
            );
        }
    }

    fn draw_font_color_control(
        &mut self,
        frame: &mut Frame,
        index: usize,
        target: FontTarget,
        kind: FontColor,
        slide: f32,
    ) {
        let hit = [131. + index as f32 * 342., 398. - 35. * slide, 321., 42.];
        let [x, y, w, _] = hit;
        let (ink, scale, lift) = self.settings_hover_style(hit);
        let rgb = self.font_preferences.color(target, kind);
        let radius = 9. * scale;
        let cy = y + 21. - lift;
        let cx = x + 16.;
        rounded_all_corners(
            frame,
            [
                cx - radius - 1.5,
                cy - radius - 1.5,
                2. * radius + 3.,
                2. * radius + 3.,
            ],
            color([245, 254, 238], 0.9),
            radius + 1.5,
            0.,
        );
        rounded_all_corners(
            frame,
            [cx - radius, cy - radius, 2. * radius, 2. * radius],
            color(rgb, 1.),
            radius,
            0.,
        );
        let [r, g, b] = rgb;
        frame.text(
            format!("font_color{index}"),
            format!("{}   #{r:02X}{g:02X}{b:02X}", kind.label()),
            [x + 36., y + 10. - lift, w - 43., 27.],
            16.,
            ink,
        );
        self.buttons.push(Button {
            rect: hit,
            action: Action::OpenFontColor(kind),
        });
    }

    fn draw_font_color_picker(&mut self, frame: &mut Frame, kind: FontColor) {
        self.buttons.clear();
        self.panel.sliders.clear();
        self.buttons.push(Button {
            rect: [0., 0., 1280., 720.],
            action: Action::CloseFontColor,
        });
        self.buttons.push(Button {
            rect: [340., 220., 600., 366.],
            action: Action::Ignore,
        });
        frame.begin_overlay();
        frame.rect([0., 0., 1280., 720.], [0.02, 0.04, 0.06, 0.35]);
        frame.rect([340., 220., 600., 366.], [0.97, 0.96, 0.92, 1.]);
        frame.text(
            "color_heading",
            kind.label(),
            [365., 234., 400., 40.],
            26.,
            INK,
        );
        self.button(
            frame,
            "color_done",
            "完成",
            [825., 235., 90., 40.],
            Action::CloseFontColor,
            true,
            false,
        );
        let target = self.font_edit_target;
        let color = self.font_preferences.color(target, kind);
        frame.rect(
            [365., 286., 75., 30.],
            [
                color[0] as f32 / 255.,
                color[1] as f32 / 255.,
                color[2] as f32 / 255.,
                1.,
            ],
        );
        frame.text(
            "color_hex",
            format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]),
            [460., 283., 400., 34.],
            22.,
            INK,
        );
        for (channel, label) in ["R", "G", "B"].into_iter().enumerate() {
            let y = 332. + channel as f32 * 50.;
            let slider = SliderTarget::FontColor(target, kind, channel);
            frame.text(
                format!("color_channel{channel}"),
                label,
                [365., y + 4., 38., 30.],
                20.,
                INK,
            );
            self.settings_slider(
                frame,
                &format!("color_channel{channel}_slider"),
                [405., y, 490., 36.],
                slider,
                true,
            );
        }
        for (index, color) in [
            [242, 246, 254],
            [255, 231, 168],
            [151, 215, 255],
            [177, 236, 186],
            [255, 169, 187],
            [16, 22, 32],
        ]
        .into_iter()
        .enumerate()
        {
            let x = 365. + index as f32 * 90.;
            frame.rect(
                [x, 504., 70., 32.],
                [
                    color[0] as f32 / 255.,
                    color[1] as f32 / 255.,
                    color[2] as f32 / 255.,
                    1.,
                ],
            );
            self.buttons.push(Button {
                rect: [x, 504., 70., 32.],
                action: Action::FontColorPreset(color),
            });
        }
        frame.text(
            "color_help",
            "拖动 RGB 滑块或选择色块 · 即时预览并自动保存",
            [365., 549., 550., 27.],
            17.,
            MUTED,
        );
    }

    fn draw_font_browser(&mut self, f: &mut Frame, target: FontTarget, slide: f32) {
        let y = 460. - 44. * slide;
        let bottom = 608.;
        let panel = [116., y, 546., bottom - y];
        rounded_all_corners(f, panel, color([237, 246, 235], 0.89), 10., 0.);
        rounded_all_corners(f, panel, color([94, 138, 113], 0.42), 10., 1.);
        let fit = self
            .available_fonts
            .iter()
            .filter(|family| family.missing[target.index()].is_empty())
            .count();
        for (all, x, width, label, count) in [
            (false, 126., 137., "适合当前用途", fit),
            (true, 270., 111., "全部字体", self.available_fonts.len()),
        ] {
            let selected = self.font_browser.all == all;
            f.text(
                format!("font_scope{all}"),
                format!("{label}  {count}"),
                [x + 4., y + 8., width - 4., 24.],
                14.,
                if selected { INK } else { MUTED },
            );
            if selected {
                f.rect([x, y + 32., width, 2.], color([54, 114, 88], 0.92));
            }
            self.buttons.push(Button {
                rect: [x, y, width, 35.],
                action: Action::FontScope(all),
            });
        }
        let search = [485., y + 4., 168., 27.];
        rounded_all_corners(f, search, color([249, 253, 247], 0.94), 7., 0.);
        rounded_all_corners(f, search, color([90, 140, 110], 0.55), 7., 1.);
        let typed = format!("{}{}", self.font_browser.query, self.font_browser.preedit);
        let placeholder = typed.is_empty() && !self.font_search_active();
        let text = if placeholder {
            "搜索中文名或英文名".into()
        } else {
            // Keep the caret and the end of a long query inside the compact field.
            let mut tail = String::new();
            let mut width = 0;
            for c in typed.chars().rev() {
                width += if c.is_ascii() { 1 } else { 2 };
                if width > 20 {
                    break;
                }
                tail.push(c);
            }
            let mut text: String = tail.chars().rev().collect();
            if self
                .font_browser
                .caret_started
                .is_some_and(|start| start.elapsed().as_millis() % 1000 < 500)
            {
                text.push('|');
            }
            text
        };
        f.text(
            "font_search",
            text,
            [search[0] + 9., search[1] + 4., 151., 22.],
            14.,
            if placeholder { MUTED } else { INK },
        );
        self.buttons.push(Button {
            rect: search,
            action: Action::FontSearch,
        });
        let list_y = y + 36.;
        f.rect([117., list_y, 544., 1.], color([104, 144, 120], 0.34));
        let row_h = ((bottom - list_y - 1.) / VISIBLE_FONTS as f32).min(OPTION_HEIGHT);
        for (row, &index) in self
            .font_browser
            .matches
            .iter()
            .skip(self.font_dropdown_offset)
            .take(VISIBLE_FONTS)
            .enumerate()
        {
            let family = &self.available_fonts[index];
            let pos = self.font_dropdown_offset + row;
            let top = list_y + 1. + row as f32 * row_h;
            let rect = [120., top, 534., row_h];
            if pos == self.font_dropdown_focus {
                rounded_all_corners(f, rect, color([176, 210, 186], 0.7), 4., 0.);
                f.rect([120., top + 3., 2., row_h - 6.], color([56, 117, 86], 0.94));
            }
            let text_y = top + (row_h - 21.) * 0.5;
            let alias = family.label != family.name && row_h >= 29.;
            f.text(
                format!("font_option{row}"),
                &family.label,
                [130., if alias { top } else { text_y }, 224., 23.],
                if alias { 14. } else { 15. },
                INK,
            );
            f.text.last_mut().unwrap().clip =
                Some([130., top, 222., if alias { 18. } else { row_h }]);
            if alias {
                f.text(
                    format!("font_alias{row}"),
                    family.name.trim_end_matches(" (Authorization Required)"),
                    [130., top + 16., 224., 15.],
                    10.,
                    MUTED,
                );
                f.text.last_mut().unwrap().clip = Some([130., top + 16., 222., row_h - 16.]);
            }
            f.text(
                format!("font_sample{row}"),
                PICKER_SAMPLES[target.index()],
                [365., text_y, 252., 24.],
                16.,
                INK,
            );
            f.text
                .last_mut()
                .unwrap()
                .set_family_override(&family.name, target);
            if family.name == self.font_preferences.family(target) {
                f.text("font_saved_mark", "✓", [628., text_y, 22., 24.], 15., INK);
            }
            self.buttons.push(Button {
                rect,
                action: Action::SelectFont(target, family.name.clone()),
            });
        }
        let count = self.font_browser.matches.len();
        if count == 0 {
            f.text(
                "font_empty",
                "没有匹配的字体",
                [136., list_y + 14., 390., 30.],
                16.,
                MUTED,
            );
            if !self.font_browser.all
                && self
                    .available_fonts
                    .iter()
                    .any(|f| f.search.contains(&search_key(&self.font_browser.query)))
            {
                let rect = [133., list_y + 48., 170., 30.];
                f.text("font_search_all", "在全部字体中查找", rect, 15., INK);
                self.buttons.push(Button {
                    rect,
                    action: Action::FontScope(true),
                });
            }
        } else if count > VISIBLE_FONTS {
            let track = row_h * VISIBLE_FONTS as f32;
            let thumb = (track * VISIBLE_FONTS as f32 / count as f32).max(10.);
            let offset =
                self.font_dropdown_offset as f32 / (count - VISIBLE_FONTS) as f32 * (track - thumb);
            f.rect(
                [656., list_y + 1. + offset, 3., thumb],
                color([89, 133, 104], 0.65),
            );
        }

        self.draw_candidate_preview(f, target, y);
    }

    fn draw_candidate_preview(&mut self, f: &mut Frame, target: FontTarget, y: f32) {
        let candidate = self.candidate_font();
        let language = ["中文示例", "日文示例", "UI 文字"][target.index()];
        f.text(
            "font_preview_label",
            format!("文本效果预览 · {language}"),
            [684., y, 470., 24.],
            16.,
            MUTED,
        );
        let scene = [684., y + 26., 480., 544. - y - 26.];
        self.settings_scene_image(f, scene);
        let ui_sample = target == FontTarget::Ui;
        f.rect(
            [684., 496., 480., 48.],
            if ui_sample {
                color([231, 243, 231], 0.94)
            } else {
                color([31, 57, 48], 0.88)
            },
        );
        let name = candidate.map_or(self.font_preferences.family(target), |family| {
            family.name.as_str()
        });
        f.text(
            "font_picker_speaker",
            ["女孩", "少女", "菜单"][target.index()],
            [698., 498., 440., 16.],
            12.,
            if ui_sample {
                MUTED
            } else {
                [229, 241, 230, 255]
            },
        );
        let speaker = f.text.last_mut().unwrap();
        speaker.font = target;
        speaker.set_family_override(name, target);
        f.text(
            "font_picker_sample",
            PICKER_SAMPLES[target.index()],
            [698., 514., 453., 28.],
            21.,
            if ui_sample { INK } else { [242, 246, 254, 255] },
        );
        let sample = f.text.last_mut().unwrap();
        sample.font = target;
        sample.set_family_override(name, target);
        let choice = candidate.map(|f| {
            (
                f.name.clone(),
                f.label.clone(),
                f.missing[target.index()].clone(),
            )
        });
        if let Some((_, label, missing)) = &choice {
            f.text(
                "font_candidate_name",
                label,
                [684., 551., 296., 25.],
                15.,
                INK,
            );
            f.text.last_mut().unwrap().clip = Some([684., 549., 295., 26.]);
            if !missing.is_empty() {
                f.text(
                    "font_fallback",
                    format!("使用备用字体的字：{missing}"),
                    [684., 578., 480., 26.],
                    13.,
                    MUTED,
                );
            }
        }
        if choice
            .as_ref()
            .is_none_or(|(_, _, missing)| missing.is_empty())
        {
            f.text(
                "font_picker_keys",
                "↑ ↓ 预览　Enter 选用　Esc 取消",
                [684., 578., 480., 26.],
                13.,
                MUTED,
            );
        }
        for (apply, x, width, label) in
            [(false, 984., 69., "取消"), (true, 1061., 103., "选用字体")]
        {
            let rect = [x, 550., width, 31.];
            rounded_all_corners(
                f,
                rect,
                if apply {
                    color([49, 108, 83], if choice.is_some() { 0.96 } else { 0.42 })
                } else {
                    color([240, 247, 237], 0.85)
                },
                7.,
                0.,
            );
            f.text(
                format!("font_picker_action{apply}"),
                label,
                [x, 555., width, 25.],
                15.,
                if apply { [245, 252, 244, 255] } else { INK },
            );
            f.text.last_mut().unwrap().style.centered = true;
            if !apply {
                self.buttons.push(Button {
                    rect,
                    action: Action::CloseFontDropdown,
                });
            } else if let Some((name, _, _)) = &choice {
                self.buttons.push(Button {
                    rect,
                    action: Action::SelectFont(target, name.clone()),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{View, tests::temporary_ui};
    use super::*;
    use crate::fonts::FontPreferences;

    #[test]
    fn preview_follows_the_last_font_or_subtitle_selection() {
        let (mut ui, path) = temporary_ui("font-preview-language");
        ui.perform(Action::Open(View::Fonts));
        for mode in TextMode::ALL {
            ui.perform(Action::TextMode(mode));
            for target in [FontTarget::Game, FontTarget::Japanese, FontTarget::Ui] {
                ui.perform(Action::FontEditTarget(target));
                let frame = ui.frame();
                assert_eq!(ui.settings.text_mode, mode);
                if target == FontTarget::Ui {
                    assert!(
                        frame
                            .text
                            .iter()
                            .any(|t| t.id == "font_preview1" && t.font == target)
                    );
                } else {
                    let sample = frame.text.iter().find(|t| t.id == "font_preview0").unwrap();
                    let speaker = frame
                        .text
                        .iter()
                        .find(|t| t.id == "font_preview_speaker")
                        .unwrap();
                    let (line, name) = if target == FontTarget::Japanese {
                        ("「この学校は、好きですか」", "女の子")
                    } else {
                        ("「你喜欢这所学校吗？」", "女孩")
                    };
                    assert_eq!((sample.font, sample.value.as_str()), (target, line));
                    assert_eq!((speaker.font, speaker.value.as_str()), (target, name));
                    assert!(!frame.text.iter().any(|t| t.id == "font_preview0.secondary"));
                }
                // Repeating the current subtitle selection must also restore its preview.
                ui.perform(Action::TextMode(mode));
                let frame = ui.frame();
                assert_eq!(ui.font_edit_target, target);
                let primary = frame.text.iter().find(|t| t.id == "font_preview0").unwrap();
                assert_eq!(primary.font, mode.primary());
                let secondary = frame
                    .text
                    .iter()
                    .find(|t| t.id == "font_preview0.secondary");
                assert_eq!(secondary.is_some(), mode.bilingual());
                if let Some(secondary) = secondary {
                    assert_ne!(primary.font, secondary.font);
                    assert!(primary.rect[1] >= secondary.rect[1] + secondary.rect[3]);
                    assert!(primary.size > secondary.size);
                }
            }
        }
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn fonts_apply_independently_to_story_and_ui_and_survive_restart() {
        let (mut ui, path) = temporary_ui("font-preferences");
        let families = vec![DEFAULT_FAMILY.into(), "Game Test".into(), "UI Test".into()];
        ui.set_available_fonts(families.clone());
        ui.perform(Action::SelectFont(FontTarget::Game, "Game Test".into()));
        ui.perform(Action::SelectFont(FontTarget::Ui, "UI Test".into()));
        ui.perform(Action::Jump("hill.sigh".into()));
        ui.director.now_ms += 500; // Finish the dialogue window's entrance fade.
        let frame = ui.frame();
        for id in ["speaker", "dialogue"] {
            let text = frame.text.iter().find(|text| text.id == id).unwrap();
            assert_eq!(frame.fonts.family(text.font), "Game Test");
        }
        let settings = frame
            .text
            .iter()
            .find(|text| text.id == "preferences")
            .unwrap();
        assert_eq!(frame.fonts.family(settings.font), "UI Test");
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        let choices = ui.frame();
        let choice = choices
            .text
            .iter()
            .find(|text| text.id == "choice0")
            .unwrap();
        assert_eq!(choices.fonts.family(choice.font), "Game Test");
        ui.perform(Action::Choice(0));
        ui.perform(Action::Open(View::History));
        let history = ui.frame();
        assert!(
            history
                .text
                .iter()
                .any(|text| text.id.starts_with("history_text"))
        );
        for text in history.text.iter().filter(|text| {
            text.id.starts_with("history_text") || text.id.starts_with("history_name")
        }) {
            assert_eq!(history.fonts.family(text.font), "Game Test");
        }
        let mut reopened = Ui::new(path.clone()).unwrap();
        reopened.set_available_fonts(families);
        assert_eq!(reopened.font_preferences, ui.font_preferences);
        reopened.perform(Action::SelectFont(FontTarget::Ui, "Missing".into()));
        assert_eq!(reopened.font_preferences.ui, "UI Test");
        reopened.perform(Action::Open(View::Fonts));
        let preview = reopened.frame();
        assert_eq!(
            preview
                .text
                .iter()
                .find(|text| text.id == "font_preview0")
                .unwrap()
                .font,
            FontTarget::Game
        );
        reopened.perform(Action::FontEditTarget(FontTarget::Ui));
        let preview = reopened.frame();
        assert_eq!(
            preview
                .text
                .iter()
                .find(|text| text.id == "font_preview1")
                .unwrap()
                .font,
            FontTarget::Ui
        );
        reopened.perform(Action::ResetFonts);
        assert_eq!(
            FontPreferences::load(&reopened.font_preferences_path).unwrap(),
            FontPreferences::default()
        );
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn search_and_preview_do_not_write_until_a_font_is_chosen() {
        let (mut ui, path) = temporary_ui("font-browser-search");
        let mut latin = FontFamily::from("Latin Example");
        latin.search.push_str(" 西文字体");
        latin.missing = ["你".into(), "好".into(), "档".into()];
        ui.set_available_fonts(vec![latin]);
        ui.perform(Action::Open(View::Fonts));
        ui.settings.no_window_animation = true;
        ui.frame();
        ui.perform(Action::FontDropdown(FontTarget::Game));
        assert_eq!(ui.font_browser.matches.len(), 1);
        ui.perform(Action::FontSearch);
        ui.type_font_query("西文字体");
        assert!(ui.candidate_font().is_none());
        ui.perform(Action::FontScope(true));
        assert_eq!(ui.candidate_font().unwrap().name, "Latin Example");
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "font_fallback" && t.value.contains("你"))
        );
        ui.font_dropdown_key(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.font_preferences.game, DEFAULT_FAMILY);
        assert!(!ui.font_preferences_path.exists());
        ui.perform(Action::FontDropdown(FontTarget::Game));
        ui.perform(Action::FontEditTarget(FontTarget::Japanese));
        ui.perform(Action::FontScope(true));
        ui.perform(Action::FontSearch);
        ui.font_search_preedit("西".into());
        assert!(ui.font_browser.query.is_empty());
        ui.type_font_query("latin ex");
        assert_eq!(ui.candidate_font().unwrap().name, "Latin Example");
        ui.font_dropdown_key(&Key::Named(NamedKey::Enter));
        let saved = FontPreferences::load(&ui.font_preferences_path).unwrap();
        assert_eq!(saved.game, DEFAULT_FAMILY);
        assert_eq!(saved.japanese, "Latin Example");
        ui.perform(Action::FontDropdown(FontTarget::Japanese));
        assert!(ui.font_browser.all);
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn inline_browser_scroll_keyboard_selection_and_back_are_independent() {
        let (mut ui, path) = temporary_ui("font-dropdown");
        ui.font_preferences.game = "Missing".into();
        ui.set_available_fonts(
            (0..20)
                .map(|i| FontFamily::from(format!("Test {i}").as_str()))
                .collect(),
        );
        assert_eq!(ui.font_preferences.game, DEFAULT_FAMILY);
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::Open(View::Fonts));
        ui.settings_design.tick(400, true);
        ui.menu.tick(400, true);
        let subtitle_y = |ui: &mut Ui| {
            ui.frame()
                .text
                .into_iter()
                .find(|t| t.id == "text_mode_label")
                .unwrap()
                .rect[1]
        };
        let closed = subtitle_y(&mut ui);
        ui.perform(Action::FontDropdown(FontTarget::Game));
        assert_eq!(subtitle_y(&mut ui), closed);
        ui.settings_design.tick(140, true);
        let middle = subtitle_y(&mut ui);
        ui.settings_design.tick(140, true);
        assert!(closed > middle && middle > subtitle_y(&mut ui));
        ui.perform(Action::FontDropdownScroll(100));
        assert_eq!(ui.font_dropdown_offset, 21 - VISIBLE_FONTS);
        ui.perform(Action::FontDropdownScroll(-100));
        assert_eq!(ui.font_dropdown_offset, 0);
        ui.font_dropdown_key(&Key::Named(NamedKey::End));
        assert_eq!(ui.font_dropdown_focus, 20);
        ui.font_dropdown_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.font_preferences.game, "Test 19");
        assert_eq!(ui.font_preferences.ui, DEFAULT_FAMILY);
        assert_eq!(ui.font_dropdown, None);
        ui.perform(Action::FontDropdown(FontTarget::Ui));
        ui.frame();
        assert!(
            ui.buttons
                .iter()
                .any(|button| matches!(button.action, Action::FontScope(true)))
        );
        assert!(
            ui.buttons
                .iter()
                .any(|button| matches!(button.action, Action::FontEditTarget(_)))
        );
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.font_dropdown, None);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Title);
        std::fs::remove_dir_all(path).unwrap();
    }
}
