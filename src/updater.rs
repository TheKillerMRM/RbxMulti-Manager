use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const APP_VERSION: &str = "1.0.3";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag: String,
    #[allow(dead_code)]
    pub name: String,
    pub published_at: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub html_url: String,
}

#[derive(Debug, Clone)]
pub struct InstallOutcome {
    pub message: String,
    pub should_exit: bool,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

pub fn is_portable_mode() -> bool {
    static PORTABLE: OnceLock<bool> = OnceLock::new();
    *PORTABLE.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("portable.flag").is_file()))
            .unwrap_or(false)
    })
}

pub fn parse_semver(tag: &str) -> (u32, u32, u32) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.');
    let major = parts
        .next()
        .and_then(|s| {
            s.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|s| {
            s.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| {
            s.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(remote_tag: &str, current: &str) -> bool {
    parse_semver(remote_tag) > parse_semver(current)
}

pub fn fetch_github_releases(repo: &str) -> Result<Vec<ReleaseInfo>, String> {
    let repo_clean = repo
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_matches('/');
    if !repo_clean.contains('/') {
        return Err("Repositório GitHub inválido. Use o formato dono/repositorio.".to_string());
    }

    let url = format!(
        "https://api.github.com/repos/{}/releases?per_page=15",
        repo_clean
    );
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .build();

    let resp = agent
        .get(&url)
        .set("User-Agent", &format!("RbxMultiManager/{}", APP_VERSION))
        .set("Accept", "application/vnd.github+json")
        .call();

    match resp {
        Ok(r) => {
            let raw: Vec<GhRelease> = r
                .into_json()
                .map_err(|e| format!("Erro ao ler releases do GitHub: {}", e))?;
            let is_portable = is_portable_mode();
            let mut out = Vec::new();
            for gh in raw.into_iter().filter(|g| !g.draft) {
                let best_asset = if is_portable {
                    // Portable mode prefers the official portable .zip package directly
                    // (no loose standalone .exe required in GitHub Releases), while remaining
                    // backwards-compatible with standalone .exe assets if present.
                    gh.assets
                        .iter()
                        .find(|a| {
                            let l = a.name.to_ascii_lowercase();
                            l.ends_with(".zip") && (l.contains("port") || l.contains("rbx"))
                        })
                        .or_else(|| {
                            gh.assets
                                .iter()
                                .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
                        })
                        .or_else(|| {
                            gh.assets.iter().find(|a| {
                                let l = a.name.to_ascii_lowercase();
                                l.ends_with(".exe") && !l.contains("setup")
                            })
                        })
                        .or_else(|| {
                            gh.assets
                                .iter()
                                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
                        })
                } else {
                    gh.assets
                        .iter()
                        .find(|a| {
                            let l = a.name.to_ascii_lowercase();
                            l.ends_with(".exe") && l.contains("setup")
                        })
                        .or_else(|| {
                            gh.assets
                                .iter()
                                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
                        })
                        .or_else(|| {
                            gh.assets
                                .iter()
                                .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
                        })
                };
                let date = gh
                    .published_at
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .take(10)
                    .collect::<String>();
                out.push(ReleaseInfo {
                    tag: gh.tag_name.clone(),
                    name: gh
                        .name
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or(gh.tag_name),
                    published_at: date,
                    download_url: best_asset.map(|a| a.browser_download_url.clone()),
                    asset_name: best_asset.map(|a| a.name.clone()),
                    html_url: gh
                        .html_url
                        .unwrap_or_else(|| format!("https://github.com/{}/releases", repo_clean)),
                });
            }
            Ok(out)
        }
        Err(ureq::Error::Status(404, _)) => Err(format!(
            "Repositório '{}' não encontrado ou sem releases publicadas.",
            repo_clean
        )),
        Err(ureq::Error::Status(403, _)) => Err(
            "Limite de requisições da API do GitHub atingido. Tente novamente em alguns minutos."
                .to_string(),
        ),
        Err(ureq::Error::Status(code, _)) => Err(format!("GitHub retornou erro HTTP {}.", code)),
        Err(e) => Err(format!("Falha ao conectar ao GitHub: {}", e)),
    }
}

fn ps_single_quote(s: &str) -> String {
    s.replace('\'', "''")
}

/// Finds the extracted root folder containing `RbxMultiManager.exe` (flat or 1 nested subdir).
fn find_staged_portable_root(stage_dir: &Path) -> Option<PathBuf> {
    if stage_dir.join("RbxMultiManager.exe").is_file() {
        return Some(stage_dir.to_path_buf());
    }
    let entries = fs::read_dir(stage_dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("RbxMultiManager.exe").is_file() {
            return Some(p);
        }
    }
    None
}

/// Builds a self-cleaning PowerShell helper script that waits for the current PID to exit,
/// safely replaces `RbxMultiManager.exe` (and optional `RbxMultiSensors\` / `LEIA-ME.txt`)
/// without touching `data\` or `portable.flag`, relaunches the updated binary, and deletes itself.
fn build_portable_updater_script(
    wait_pid: u32,
    staged_root: &Path,
    target_dir: &Path,
    target_exe: &Path,
    zip_path: &Path,
    stage_dir: &Path,
) -> String {
    let src = ps_single_quote(&staged_root.display().to_string());
    let dst = ps_single_quote(&target_dir.display().to_string());
    let exe = ps_single_quote(&target_exe.display().to_string());
    let zip = ps_single_quote(&zip_path.display().to_string());
    let stage = ps_single_quote(&stage_dir.display().to_string());

    format!(
        "\u{FEFF}$ErrorActionPreference = 'SilentlyContinue'\r\n\
         $WaitPid = {wait_pid}\r\n\
         $SrcDir = '{src}'\r\n\
         $DstDir = '{dst}'\r\n\
         $TargetExe = '{exe}'\r\n\
         $ZipPath = '{zip}'\r\n\
         $StageDir = '{stage}'\r\n\
         \r\n\
         # 1. Wait until the current RbxMultiManager process fully exits\r\n\
         for ($i = 0; $i -lt 50; $i++) {{\r\n\
           if (-not (Get-Process -Id $WaitPid -ErrorAction SilentlyContinue)) {{ break }}\r\n\
           Start-Sleep -Milliseconds 300\r\n\
         }}\r\n\
         Start-Sleep -Milliseconds 350\r\n\
         \r\n\
         # 2. Stop any lingering RbxMultiSensors.exe running from this portable folder\r\n\
         $SensorsPrefix = (Join-Path $DstDir 'RbxMultiSensors').ToLowerInvariant()\r\n\
         Get-Process -Name 'RbxMultiSensors' -ErrorAction SilentlyContinue | ForEach-Object {{\r\n\
           try {{\r\n\
             if ($_.Path -and $_.Path.ToLowerInvariant().StartsWith($SensorsPrefix)) {{\r\n\
               Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue\r\n\
             }}\r\n\
           }} catch {{}}\r\n\
         }}\r\n\
         Start-Sleep -Milliseconds 200\r\n\
         \r\n\
         # 3. Replace main executable with retry (preserves data\\ and portable.flag)\r\n\
         $SrcExe = Join-Path $SrcDir 'RbxMultiManager.exe'\r\n\
         $BackupExe = Join-Path $DstDir 'RbxMultiManager.old.exe'\r\n\
         $Copied = $false\r\n\
         if (Test-Path -LiteralPath $SrcExe) {{\r\n\
           for ($r = 0; $r -lt 10; $r++) {{\r\n\
             try {{\r\n\
               if (Test-Path -LiteralPath $BackupExe) {{ Remove-Item -LiteralPath $BackupExe -Force -ErrorAction SilentlyContinue }}\r\n\
               if (Test-Path -LiteralPath $TargetExe) {{ Move-Item -LiteralPath $TargetExe -Destination $BackupExe -Force }}\r\n\
               Copy-Item -LiteralPath $SrcExe -Destination $TargetExe -Force\r\n\
               $Copied = $true\r\n\
               break\r\n\
             }} catch {{\r\n\
               if ((-not (Test-Path -LiteralPath $TargetExe)) -and (Test-Path -LiteralPath $BackupExe)) {{\r\n\
                 Move-Item -LiteralPath $BackupExe -Destination $TargetExe -Force -ErrorAction SilentlyContinue\r\n\
               }}\r\n\
               Start-Sleep -Milliseconds 500\r\n\
             }}\r\n\
           }}\r\n\
         }}\r\n\
         \r\n\
         # 4. Update bundled documentation and sensor bridge (never touches data\\ or portable.flag)\r\n\
         if ($Copied) {{\r\n\
           $SrcReadme = Join-Path $SrcDir 'LEIA-ME.txt'\r\n\
           if (Test-Path -LiteralPath $SrcReadme) {{\r\n\
             Copy-Item -LiteralPath $SrcReadme -Destination (Join-Path $DstDir 'LEIA-ME.txt') -Force -ErrorAction SilentlyContinue\r\n\
           }}\r\n\
           $SrcSensors = Join-Path $SrcDir 'RbxMultiSensors'\r\n\
           if (Test-Path -LiteralPath $SrcSensors) {{\r\n\
             $DstSensors = Join-Path $DstDir 'RbxMultiSensors'\r\n\
             New-Item -ItemType Directory -Force -Path $DstSensors | Out-Null\r\n\
             Copy-Item -Path (Join-Path $SrcSensors '*') -Destination $DstSensors -Recurse -Force -ErrorAction SilentlyContinue\r\n\
           }}\r\n\
           Remove-Item -LiteralPath $BackupExe -Force -ErrorAction SilentlyContinue\r\n\
         }}\r\n\
         \r\n\
         # 5. Relaunch updated binary and clean up temporary files\r\n\
         if (Test-Path -LiteralPath $TargetExe) {{\r\n\
           Start-Process -FilePath $TargetExe -WorkingDirectory $DstDir\r\n\
         }}\r\n\
         Remove-Item -LiteralPath $ZipPath -Force -ErrorAction SilentlyContinue\r\n\
         Remove-Item -LiteralPath $StageDir -Recurse -Force -ErrorAction SilentlyContinue\r\n\
         Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\r\n"
    )
}

#[cfg(windows)]
fn spawn_portable_zip_update(bytes: &[u8], safe_tag: &str, rel_tag: &str) -> Result<InstallOutcome, String> {
    let cur_exe =
        std::env::current_exe().map_err(|e| format!("Erro ao localizar executável: {}", e))?;
    let target_dir = cur_exe
        .parent()
        .ok_or_else(|| "Diretório do executável inválido.".to_string())?;
    let cur_pid = std::process::id();
    let temp_dir = std::env::temp_dir();

    let zip_path = temp_dir.join(format!("RbxMultiManager-update-{}-{}.zip", safe_tag, cur_pid));
    let stage_dir = temp_dir.join(format!("RbxMultiManager-stage-{}-{}", safe_tag, cur_pid));
    let script_path = temp_dir.join(format!("RbxMultiManager-apply-{}-{}.ps1", safe_tag, cur_pid));

    let _ = fs::remove_dir_all(&stage_dir);
    fs::write(&zip_path, bytes).map_err(|e| format!("Erro ao gravar pacote portátil: {}", e))?;
    fs::create_dir_all(&stage_dir)
        .map_err(|e| format!("Erro ao criar pasta temporária: {}", e))?;

    let expand_cmd = format!(
        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        ps_single_quote(&zip_path.display().to_string()),
        ps_single_quote(&stage_dir.display().to_string())
    );
    let status = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &expand_cmd,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Falha ao extrair atualização portátil: {}", e))?;

    if !status.success() {
        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir_all(&stage_dir);
        return Err("Erro ao extrair o arquivo ZIP da atualização.".to_string());
    }

    let Some(staged_root) = find_staged_portable_root(&stage_dir) else {
        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir_all(&stage_dir);
        return Err("RbxMultiManager.exe não encontrado dentro do pacote ZIP.".to_string());
    };

    let script = build_portable_updater_script(
        cur_pid,
        &staged_root,
        target_dir,
        &cur_exe,
        &zip_path,
        &stage_dir,
    );
    fs::write(&script_path, script.as_bytes())
        .map_err(|e| format!("Erro ao criar script auxiliar de atualização: {}", e))?;

    std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
            &script_path.display().to_string(),
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Erro ao iniciar script auxiliar de atualização: {}", e))?;

    Ok(InstallOutcome {
        message: format!(
            "Atualização {} extraída! Fechando para aplicar e reiniciar...",
            rel_tag
        ),
        should_exit: true,
    })
}

pub fn download_and_install_release(rel: &ReleaseInfo) -> Result<InstallOutcome, String> {
    let Some(ref url) = rel.download_url else {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &rel.html_url])
                .spawn();
        }
        return Ok(InstallOutcome {
            message: format!(
                "Página da versão {} aberta no navegador (sem pacote direto anexado).",
                rel.tag
            ),
            should_exit: false,
        });
    };

    let asset = rel.asset_name.as_deref().unwrap_or("RbxMultiManager.exe");
    let lower = asset.to_ascii_lowercase();

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(90))
        .build();
    let resp = agent
        .get(url)
        .set("User-Agent", &format!("RbxMultiManager/{}", APP_VERSION))
        .call()
        .map_err(|e| format!("Falha ao baixar {}: {}", asset, e))?;

    let mut bytes = Vec::new();
    resp.into_reader()
        .take(128 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Erro ao ler download: {}", e))?;

    if bytes.len() < 32 * 1024 {
        return Err("Arquivo baixado parece inválido ou incompleto.".to_string());
    }

    let safe_tag: String = rel
        .tag
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
        .collect();

    if lower.ends_with(".exe") && lower.contains("setup") {
        let dest = std::env::temp_dir().join(format!("RbxMultiManager-Setup-{}.exe", safe_tag));
        fs::write(&dest, &bytes).map_err(|e| format!("Erro ao salvar instalador: {}", e))?;
        #[cfg(windows)]
        {
            std::process::Command::new(&dest)
                .spawn()
                .map_err(|e| format!("Erro ao abrir instalador: {}", e))?;
        }
        return Ok(InstallOutcome {
            message: format!(
                "Instalador da versão {} iniciado! Siga as instruções na tela.",
                rel.tag
            ),
            should_exit: false,
        });
    }

    #[cfg(windows)]
    if lower.ends_with(".zip") && is_portable_mode() {
        return spawn_portable_zip_update(&bytes, &safe_tag, &rel.tag);
    }

    if lower.ends_with(".exe") {
        let cur_exe =
            std::env::current_exe().map_err(|e| format!("Erro ao localizar executável: {}", e))?;
        let dir = cur_exe
            .parent()
            .ok_or_else(|| "Diretório do executável inválido.".to_string())?;
        let new_path = dir.join(format!("RbxMultiManager-new-{}.exe", safe_tag));
        let old_path = dir.join("RbxMultiManager.old.exe");
        fs::write(&new_path, &bytes).map_err(|e| format!("Erro ao gravar nova versão: {}", e))?;
        let _ = fs::remove_file(&old_path);
        fs::rename(&cur_exe, &old_path)
            .map_err(|e| format!("Erro ao preparar substituição: {}", e))?;
        if let Err(e) = fs::rename(&new_path, &cur_exe) {
            let _ = fs::rename(&old_path, &cur_exe);
            return Err(format!("Erro ao aplicar nova versão: {}", e));
        }
        #[cfg(windows)]
        {
            let _ = std::process::Command::new(&cur_exe).spawn();
        }
        return Ok(InstallOutcome {
            message: format!("Versão {} instalada! Reiniciando o RbxMulti Manager...", rel.tag),
            should_exit: true,
        });
    }

    let dest = std::env::temp_dir().join(asset);
    fs::write(&dest, &bytes).map_err(|e| format!("Erro ao salvar arquivo: {}", e))?;
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", dest.display()))
            .spawn();
    }
    Ok(InstallOutcome {
        message: format!("Versão {} baixada em {}.", rel.tag, dest.display()),
        should_exit: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(is_newer_version("1.2.0", "1.1.9"));
        assert!(!is_newer_version("v1.0.0", "1.0.0"));
        assert!(!is_newer_version("v0.9.9", "1.0.0"));
    }

    #[test]
    fn finds_flat_and_nested_staged_roots() {
        let base = std::env::temp_dir().join(format!("rbx_upd_test_{}", std::process::id()));
        let flat = base.join("flat");
        let nested = base.join("nested").join("RbxMultiManager-Portatil");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&flat).unwrap();
        fs::create_dir_all(&nested).unwrap();
        fs::write(flat.join("RbxMultiManager.exe"), b"test").unwrap();
        fs::write(nested.join("RbxMultiManager.exe"), b"test").unwrap();

        assert_eq!(find_staged_portable_root(&flat), Some(flat.clone()));
        assert_eq!(
            find_staged_portable_root(&base.join("nested")),
            Some(nested.clone())
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn updater_script_quotes_paths_and_preserves_user_data() {
        let script = build_portable_updater_script(
            4242,
            Path::new(r"C:\Temp\stage"),
            Path::new(r"C:\Users\Joao's PC\RbxMulti-Portátil"),
            Path::new(r"C:\Users\Joao's PC\RbxMulti-Portátil\RbxMultiManager.exe"),
            Path::new(r"C:\Temp\update.zip"),
            Path::new(r"C:\Temp\stage"),
        );
        assert!(script.starts_with('\u{FEFF}'));
        assert!(script.contains("$WaitPid = 4242"));
        assert!(script.contains("Joao''s PC"));
        assert!(!script.contains("portable.flag'"));
        assert!(!script.contains("Copy-Item -Path (Join-Path $SrcDir '*')"));
    }
}
