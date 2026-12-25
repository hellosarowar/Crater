//! Crater setup for Windows.
//! Installs crater.exe + sculta-mcp.exe into %LOCALAPPDATA%\Programs\Crater,
//! adds Start Menu and desktop shortcuts, and registers an uninstall entry.
//!
//!   Crater-Setup.exe               install (shows a message box when finished)
//!   Crater-Setup.exe --silent      install, no message boxes
//!   uninstall.exe --uninstall      remove the install

use std::path::{Path, PathBuf};
use std::process::Command;

static CRATER: &[u8] = include_bytes!("../payload/crater.exe");
static MCP: &[u8] = include_bytes!("../payload/sculta-mcp.exe");
static README: &[u8] = include_bytes!("../payload/README.txt");
static ICON: &[u8] = include_bytes!("../payload/icon.ico");

const VERSION: &str = "0.1.2";
const APP_NAME: &str = "Crater";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--uninstall") {
        uninstall(has("--from-temp"));
        return;
    }
    if let Err(e) = install(has("--silent")) {
        eprintln!("Install failed: {e}");
        if !has("--silent") {
            msgbox(&format!("Crater setup failed:\n\n{e}"), "Crater setup");
        }
        std::process::exit(1);
    }
}

fn local_appdata() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "LOCALAPPDATA is not set".to_string())
}

fn install_dir() -> Result<PathBuf, String> {
    Ok(local_appdata()?.join("Programs").join("Crater"))
}

fn desktop_dir() -> Result<PathBuf, String> {
    // Prefer the shell's known folder so OneDrive-redirected desktops work too.
    let script = r#"[Environment]::GetFolderPath('Desktop')"#;
    if let Ok(out) = powershell(script) {
        let p = out.trim();
        if !p.is_empty() {
            return Ok(PathBuf::from(p));
        }
    }
    let profile = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .ok_or_else(|| "USERPROFILE is not set".to_string())?;
    Ok(profile.join("Desktop"))
}

fn start_menu_dir() -> Result<PathBuf, String> {
    let script = r#"[Environment]::GetFolderPath('Programs')"#;
    if let Ok(out) = powershell(script) {
        let p = out.trim();
        if !p.is_empty() {
            return Ok(PathBuf::from(p));
        }
    }
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "APPDATA is not set".to_string())?;
    Ok(appdata
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs"))
}

fn install(silent: bool) -> Result<(), String> {
    let dir = install_dir()?;
    println!("Installing {APP_NAME} {VERSION} to {}", dir.display());
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;

    write_file(&dir.join("crater.exe"), CRATER)?;
    write_file(&dir.join("sculta-mcp.exe"), MCP)?;
    write_file(&dir.join("README.txt"), README)?;
    write_file(&dir.join("icon.ico"), ICON)?;

    // Copy ourselves next to the app so it can act as the uninstaller.
    let me = std::env::current_exe().map_err(|e| format!("current exe: {e}"))?;
    let uninstaller = dir.join("uninstall.exe");
    if me != uninstaller {
        std::fs::copy(&me, &uninstaller).map_err(|e| format!("copy uninstaller: {e}"))?;
    }
    println!("Files written.");

    let app = dir.join("crater.exe");
    let icon = dir.join("icon.ico");
    let mut links: Vec<(PathBuf, String)> = Vec::new();
    if let Ok(d) = desktop_dir() {
        links.push((d.join("Crater.lnk"), app.display().to_string()));
    }
    if let Ok(sm) = start_menu_dir() {
        let folder = sm.join(APP_NAME);
        if std::fs::create_dir_all(&folder).is_ok() {
            links.push((folder.join("Crater.lnk"), app.display().to_string()));
            links.push((
                folder.join("Uninstall Crater.lnk"),
                format!("{} --uninstall", uninstaller.display()),
            ));
        }
    }
    for (link, target) in &links {
        if let Err(e) = make_shortcut(link, target, &icon) {
            println!("WARN shortcut {} failed: {e}", link.display());
        }
    }
    println!("Shortcuts created.");

    write_registry(&dir, &uninstaller)?;
    println!("Registered in Apps & features.");

    if !silent {
        let question = format!(
            "Crater {VERSION} is installed.\n\nInstall folder:\n{}\n\nOpen Crater now?",
            dir.display()
        );
        if msgbox_yes_no(&question, "Crater setup") {
            let _ = Command::new(&app).spawn();
        }
    }
    Ok(())
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

fn make_shortcut(link: &Path, target: &str, icon: &Path) -> Result<(), String> {
    // Split "exe --flag" into TargetPath / Arguments.
    let (exe, arg) = match target.split_once(" --") {
        Some((e, a)) => (e.to_string(), format!("--{a}")),
        None => (target.to_string(), String::new()),
    };
    let script = format!(
        "$s = New-Object -ComObject WScript.Shell; \
         $l = $s.CreateShortcut('{}'); \
         $l.TargetPath = '{}'; \
         $l.Arguments = '{}'; \
         $l.WorkingDirectory = '{}'; \
         $l.IconLocation = '{}'; \
         $l.Save()",
        ps_quote(&link.display().to_string()),
        ps_quote(&exe),
        ps_quote(&arg),
        ps_quote(
            &Path::new(&exe)
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        ),
        ps_quote(&icon.display().to_string()),
    );
    powershell(&script).map(|_| ())
}

fn write_registry(dir: &Path, uninstaller: &Path) -> Result<(), String> {
    let key = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Crater";
    let script = format!(
        "New-Item -Path '{key}' -Force | Out-Null; \
         Set-ItemProperty -Path '{key}' -Name DisplayName -Value 'Crater'; \
         Set-ItemProperty -Path '{key}' -Name DisplayVersion -Value '{VERSION}'; \
         Set-ItemProperty -Path '{key}' -Name Publisher -Value 'Crater (Sculta MCP viewport)'; \
         Set-ItemProperty -Path '{key}' -Name InstallLocation -Value '{}'; \
         Set-ItemProperty -Path '{key}' -Name DisplayIcon -Value '{}'; \
         Set-ItemProperty -Path '{key}' -Name UninstallString -Value '\"{}\" --uninstall'; \
         Set-ItemProperty -Path '{key}' -Name NoModify -Value 1 -Type DWord; \
         Set-ItemProperty -Path '{key}' -Name NoRepair -Value 1 -Type DWord",
        ps_quote(&dir.display().to_string()),
        ps_quote(&dir.join("icon.ico").display().to_string()),
        ps_quote(&uninstaller.display().to_string()),
    );
    powershell(&script).map(|_| ())
}

fn uninstall(from_temp: bool) {
    let Ok(dir) = install_dir() else {
        return;
    };
    let me = std::env::current_exe().unwrap_or_default();
    // A running exe cannot delete itself: hop to a temp copy first.
    if !from_temp && me.parent() == Some(dir.as_path()) {
        let tmp = std::env::temp_dir().join("crater-uninstall.exe");
        if std::fs::copy(&me, &tmp).is_ok() {
            let _ = Command::new(&tmp)
                .arg("--uninstall")
                .arg("--from-temp")
                .spawn();
            return;
        }
    }
    println!("Removing {}", dir.display());
    if let Ok(d) = desktop_dir() {
        let _ = std::fs::remove_file(d.join("Crater.lnk"));
    }
    if let Ok(sm) = start_menu_dir() {
        let _ = std::fs::remove_dir_all(sm.join(APP_NAME));
    }
    let _ = powershell(
        "Remove-Item -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Crater' \
         -Recurse -Force -ErrorAction SilentlyContinue",
    );
    // Give the OS a moment to release this process's own image, then remove.
    let script = format!(
        "Start-Sleep -Milliseconds 800; Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue",
        ps_quote(&dir.display().to_string())
    );
    let _ = powershell(&script);
    println!("Crater removed.");
}

fn ps_quote(s: &str) -> String {
    s.replace('\'', "''")
}

fn powershell(script: &str) -> Result<String, String> {
    let out = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
        .map_err(|e| format!("run powershell: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "powershell failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn msgbox(text: &str, title: &str) {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [System.Windows.Forms.MessageBox]::Show('{}','{}') | Out-Null",
        ps_quote(text),
        ps_quote(title)
    );
    let _ = powershell(&script);
}

fn msgbox_yes_no(text: &str, title: &str) -> bool {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $r = [System.Windows.Forms.MessageBox]::Show('{}','{}',[System.Windows.Forms.MessageBoxButtons]::YesNo); \
         if ($r -eq 'Yes') {{ 'YES' }} else {{ 'NO' }}",
        ps_quote(text),
        ps_quote(title)
    );
    matches!(powershell(&script), Ok(s) if s.contains("YES"))
}
