# Isolated Codemagic native-environment probe

This is a standalone, manual-only diagnostic branch, not a merge candidate and not a game build. It contains no game assets or application executable. Its purpose is to check a free personal M2 macOS instance before any build of the actual source. No deployment, artifacts or scheduled/webhook triggers are configured.

The reviewed application candidate remains on fix/macos-runtime-install-hardening at 83900fcce59354caba196428e84f5d0da5e99acc. This branch intentionally has no parent or application history, reducing checkout size and avoiding unrelated GitHub Actions. Only if the native environment is verified will a separate workflow fetch the fixed source commit with the approved sparse-checkout patterns.

Select this branch in Codemagic, check configuration files, and choose the Apple Silicon environment probe. Use the vendor's official Enable SSH/VNC access option if remote investigation is needed. Do not turn on billing. A VM's Metal and local audio pass does not prove physical Mac equivalence or VNC audio transmission.

After the environment probe passes, manually select **Reviewed native arm64 build and private archive** on the same free M2 type. It shallow/partially fetches exactly the reviewed fork revision using the desktop workflow's sparse patterns, installs Rust 1.94.0 and the fork's FFmpeg/libvorbis fallback, verifies audio and timeline policy, builds the existing native source, checks Mach-O and synthetic ZIP fixtures, creates and validates a private ephemeral debug .app ZIP, and runs native persistence/audio regression tests. No archive is uploaded or distributed; the scratch checkout is removed on exit. Manual only, max 60 minutes, no release credentials.
