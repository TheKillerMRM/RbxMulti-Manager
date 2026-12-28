use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::time::Duration;

pub const APP_VERSION: &str = "1.0.0";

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

pub fn parse_semver(tag: &str) -> (u32, u32, u32) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.');
    let major = parts
        .next()
        .and_then(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
        .unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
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

    let url = format!("https://api.github.com/repos/{}/releases?per_page=15", repo_clean);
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
            let is_portable = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("portable.flag").is_file()))
                .unwrap_or(false);
            let mut out = Vec::new();
            for gh in raw.into_iter().filter(|g| !g.draft) {
                let best_asset = if is_portable {
                    gh.assets
                        .iter()
                        .find(|a| {
                            let l = a.name.to_ascii_lowercase();
                            l.ends_with(".exe") && !l.contains("setup")
                        })
                        .or_else(|| {
                            gh.assets.iter().find(|a| {
                                let l = a.name.to_ascii_lowercase();
                                l.ends_with(".zip") && (l.contains("port") || l.contains("rbx"))
                            })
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
        Err(ureq::Error::Status(403, _)) => {
            Err("Limite de requisições da API do GitHub atingido. Tente novamente em alguns minutos.".to_string())
        }
        Err(ureq::Error::Status(code, _)) => Err(format!("GitHub retornou erro HTTP {}.", code)),
        Err(e) => Err(format!("Falha ao conectar ao GitHub: {}", e)),
    }
}

pub fn download_and_install_release(rel: &ReleaseInfo) -> Result<String, String> {
    let Some(ref url) = rel.download_url else {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &rel.html_url])
                .spawn();
        }
        return Ok(format!(
            "Página da versão {} aberta no navegador (sem executável direto anexado).",
            rel.tag
        ));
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
        return Ok(format!(
            "Instalador da versão {} iniciado! Siga as instruções na tela.",
            rel.tag
        ));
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
        return Ok(format!(
            "Versão {} instalada! Reiniciando o RbxMulti Manager...",
            rel.tag
        ));
    }

    let dest = std::env::temp_dir().join(asset);
    fs::write(&dest, &bytes).map_err(|e| format!("Erro ao salvar arquivo: {}", e))?;
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", dest.display()))
            .spawn();
    }
    Ok(format!("Versão {} baixada em {}.", rel.tag, dest.display()))
}
