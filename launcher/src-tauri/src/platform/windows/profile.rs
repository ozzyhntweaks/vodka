use super::command;
use crate::process::Output;
use std::{path::Path, process::Command};
pub(crate) fn ps_single_quote(text: &str) -> String {
    // PowerShell reads U+2018, U+2019, U+201A and U+201B as a single quote too.
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('\'');
    for c in text.chars() {
        quoted.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            quoted.push(c);
        }
    }
    quoted.push('\'');
    quoted
}

/// A declined UAC prompt exits 1223 (ERROR_CANCELLED), not `exit $null` (0).
#[cfg(windows)]
pub(crate) fn run_nvprofile_elevated(exe: &Path, root: &Path) -> bool {
    let script = format!(
        "try {{ $p = Start-Process -FilePath {} -ArgumentList 'nvprofile' -WorkingDirectory {} -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop }} catch {{ exit 1223 }}; if (-not $p) {{ exit 1223 }}; exit $p.ExitCode",
        ps_single_quote(&exe.to_string_lossy()),
        ps_single_quote(&root.to_string_lossy()),
    );
    command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .status()
        .is_ok_and(|s| s.success() || s.code() == Some(3))
}

pub(crate) fn nvprofile_probe(gpu: Option<&str>, exe: &Path, root: &Path) -> Option<Command> {
    if !gpu.is_some_and(|name| name.to_ascii_lowercase().contains("nvidia")) || !exe.is_file() {
        return None;
    }
    let mut probe = command(exe);
    probe.current_dir(root).arg("nvprofile");
    Some(probe)
}

/// Silently ensures the NVIDIA driver shader-heap profile is registered for
/// `vodka.exe` before launching Play; prompts UAC once only when exit code 2
/// indicates the profile needs administrator privileges to be created/updated.
pub(crate) fn ensure_nvprofile(exe: &Path, root: &Path, output: &mut Output) {
    let Some(mut probe) = nvprofile_probe(crate::hardware::detect().gpu.as_deref(), exe, root)
    else {
        return;
    };
    let Ok(status) = probe.status() else {
        return;
    };
    if status.code() == Some(2) {
        output.message("Applying NVIDIA driver shader profile (UAC prompt)…");
        output.note("NVIDIA driver shader heap profile needs one-time administrator approval.");
        if run_nvprofile_elevated(exe, root) {
            output.note("NVIDIA driver shader heap profile applied.");
        } else {
            output.note("Skipped NVIDIA driver shader heap profile (elevation canceled or failed); continuing launch.");
        }
    }
}

/// On a PC with more than one GPU (a laptop's integrated + discrete card),
/// sets Windows' per-app GPU preference for `vodka.exe` to High performance
/// before it runs, backing up the game's own adapter choice. The same HKCU
/// value as the Setup tab's "Use High performance GPU" fix; no administrator
/// approval. Other graphics settings in the value are kept.
pub(crate) fn ensure_gpu_pref(exe: &Path, output: &mut Output) {
    use super::checks::{gpu_pref_to_replace, gpu_pref_value, set_gpu_pref_high};
    let Ok(exe) = crate::pcsetup::setup_runner(exe) else {
        return;
    };
    let Ok(current) = gpu_pref_value(exe) else {
        return;
    };
    let Some(previous) = gpu_pref_to_replace(super::hardware::adapters().len(), &current) else {
        return;
    };
    match set_gpu_pref_high(exe) {
        Ok(()) => output.note(format!(
            "Windows graphics setting: vodka.exe now uses the High performance GPU (was {previous}; this PC has more than one GPU). Change it in Settings > System > Display > Graphics."
        )),
        Err(err) => output.note(format!(
            "Could not set vodka.exe to the High performance GPU ({err}); continuing launch."
        )),
    }
}
