use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
pub struct AuthUserInfo {
    pub id: u64,
    pub name: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
}

pub fn sanitize_cookie(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    if let Some(rest) = trimmed.strip_prefix(".ROBLOSECURITY=") {
        rest.split(';').next().unwrap_or(rest).trim().to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn validate_cookie(raw_cookie: &str) -> Result<AuthUserInfo, String> {
    let cookie = sanitize_cookie(raw_cookie);
    if cookie.len() < 20 {
        return Err("Cookie .ROBLOSECURITY muito curto ou inválido.".to_string());
    }

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .build();

    let resp = agent
        .get("https://users.roblox.com/v1/users/authenticated")
        .set("Cookie", &format!(".ROBLOSECURITY={}", cookie))
        .set("User-Agent", "Roblox/WinInet")
        .set("Accept", "application/json")
        .call();

    match resp {
        Ok(r) => r
            .into_json::<AuthUserInfo>()
            .map_err(|e| format!("Resposta inesperada do Roblox: {}", e)),
        Err(ureq::Error::Status(401, _)) => {
            Err("Cookie expirado ou não autorizado (HTTP 401).".to_string())
        }
        Err(ureq::Error::Status(code, _)) => {
            Err(format!("Roblox retornou erro HTTP {}.", code))
        }
        Err(e) => Err(format!("Falha de conexão com o Roblox: {}", e)),
    }
}

pub fn fetch_auth_ticket(raw_cookie: &str) -> Result<String, String> {
    let cookie = sanitize_cookie(raw_cookie);
    if cookie.len() < 20 {
        return Err("Esta conta não possui um cookie .ROBLOSECURITY válido.".to_string());
    }

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .build();

    let cookie_header = format!(".ROBLOSECURITY={}", cookie);

    let first = agent
        .post("https://auth.roblox.com/v1/authentication-ticket")
        .set("Cookie", &cookie_header)
        .set("Referer", "https://www.roblox.com/")
        .set("Origin", "https://www.roblox.com")
        .set("User-Agent", "Roblox/WinInet")
        .set("Content-Type", "application/json")
        .send_string("");

    let csrf = match first {
        Ok(r) => {
            if let Some(ticket) = r.header("rbx-authentication-ticket") {
                return Ok(ticket.to_string());
            }
            return Err("Ticket não encontrado na resposta inicial.".to_string());
        }
        Err(ureq::Error::Status(403, r)) => r
            .header("x-csrf-token")
            .map(|s| s.to_string())
            .ok_or_else(|| "Token CSRF não retornado pelo Roblox (HTTP 403).".to_string())?,
        Err(ureq::Error::Status(401, _)) => {
            return Err("Sessão expirada (HTTP 401). Atualize o cookie da conta.".to_string());
        }
        Err(e) => return Err(format!("Erro ao solicitar ticket: {}", e)),
    };

    let second = agent
        .post("https://auth.roblox.com/v1/authentication-ticket")
        .set("Cookie", &cookie_header)
        .set("X-CSRF-TOKEN", &csrf)
        .set("Referer", "https://www.roblox.com/")
        .set("Origin", "https://www.roblox.com")
        .set("User-Agent", "Roblox/WinInet")
        .set("Content-Type", "application/json")
        .send_string("");

    match second {
        Ok(r) => r
            .header("rbx-authentication-ticket")
            .map(|s| s.to_string())
            .ok_or_else(|| "Cabeçalho rbx-authentication-ticket ausente.".to_string()),
        Err(ureq::Error::Status(401, _)) => {
            Err("Sessão expirada (HTTP 401). Renove o login da conta.".to_string())
        }
        Err(ureq::Error::Status(code, _)) => {
            Err(format!("Falha ao gerar ticket (HTTP {}).", code))
        }
        Err(e) => Err(format!("Erro de rede ao gerar ticket: {}", e)),
    }
}

/// Syncs the account's official Roblox cloud theme (`Dark` / `Light`) via accountsettings.roblox.com
/// so Roblox Desktop App never overwrites local `appStorage.json` back to Light Mode on startup!
pub fn set_user_theme(raw_cookie: &str, dark_mode: bool) -> Result<(), String> {
    let cookie = sanitize_cookie(raw_cookie);
    if cookie.len() < 20 {
        return Ok(());
    }

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .build();

    let cookie_header = format!(".ROBLOSECURITY={}", cookie);
    let body = if dark_mode {
        r#"{"themeType":"Dark"}"#
    } else {
        r#"{"themeType":"Light"}"#
    };

    let first = agent
        .request("PATCH", "https://accountsettings.roblox.com/v1/themes/user")
        .set("Cookie", &cookie_header)
        .set("Referer", "https://www.roblox.com/")
        .set("Origin", "https://www.roblox.com")
        .set("User-Agent", "Roblox/WinInet")
        .set("Content-Type", "application/json")
        .send_string(body);

    let csrf = match first {
        Ok(_) => return Ok(()),
        Err(ureq::Error::Status(403, r)) => match r.header("x-csrf-token") {
            Some(tok) => tok.to_string(),
            None => return Err("Sem x-csrf-token ao aplicar tema.".to_string()),
        },
        Err(e) => return Err(format!("Falha ao sincronizar tema Roblox: {}", e)),
    };

    let second = agent
        .request("PATCH", "https://accountsettings.roblox.com/v1/themes/user")
        .set("Cookie", &cookie_header)
        .set("X-CSRF-TOKEN", &csrf)
        .set("Referer", "https://www.roblox.com/")
        .set("Origin", "https://www.roblox.com")
        .set("User-Agent", "Roblox/WinInet")
        .set("Content-Type", "application/json")
        .send_string(body);

    match second {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Falha ao atualizar tema na nuvem Roblox: {}", e)),
    }
}

#[derive(Debug, Clone)]
pub struct ParsedLaunchTarget {
    pub place_id: String,
    pub private_server_code: Option<String>,
}

pub fn parse_launch_target(input: &str) -> Result<ParsedLaunchTarget, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Informe um Place ID ou link de jogo do Roblox.".to_string());
    }
    if s.chars().all(|c| c.is_ascii_digit()) {
        return Ok(ParsedLaunchTarget {
            place_id: s.to_string(),
            private_server_code: None,
        });
    }

    let mut place_id: Option<String> = None;
    if let Some(idx) = s.find("/games/") {
        let after = &s[idx + 7..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            place_id = Some(digits);
        }
    } else if let Some(idx) = s.find("placeId=") {
        let after = &s[idx + 8..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            place_id = Some(digits);
        }
    }

    let mut private_code: Option<String> = None;
    for key in ["privateServerLinkCode=", "linkCode="] {
        if let Some(idx) = s.find(key) {
            let after = &s[idx + key.len()..];
            let code: String = after
                .chars()
                .take_while(|c| *c != '&' && !c.is_whitespace())
                .collect();
            if !code.is_empty() {
                private_code = Some(code);
                break;
            }
        }
    }

    match place_id {
        Some(pid) => Ok(ParsedLaunchTarget {
            place_id: pid,
            private_server_code: private_code,
        }),
        None => Err("Não foi possível extrair o Place ID do texto informado.".to_string()),
    }
}

pub fn url_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct ThumbnailItem {
    #[serde(rename = "imageUrl")]
    image_url: Option<String>,
    state: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ThumbnailResponse {
    data: Vec<ThumbnailItem>,
}

pub fn fetch_avatar_headshot_png(user_id: u64) -> Result<Vec<u8>, String> {
    if user_id == 0 {
        return Err("UserId inválido.".to_string());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .build();

    let api_url = format!(
        "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds={}&size=150x150&format=Png&isCircular=true",
        user_id
    );
    let resp: ThumbnailResponse = agent
        .get(&api_url)
        .set("User-Agent", "Roblox/WinInet")
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Falha ao buscar avatar: {}", e))?
        .into_json()
        .map_err(|e| format!("JSON de avatar inválido: {}", e))?;

    let img_url = resp
        .data
        .into_iter()
        .find(|item| item.state.as_deref() == Some("Completed"))
        .and_then(|item| item.image_url)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| "Avatar ainda não disponível.".to_string())?;

    let img_resp = agent
        .get(&img_url)
        .set("User-Agent", "Roblox/WinInet")
        .call()
        .map_err(|e| format!("Falha ao baixar imagem do avatar: {}", e))?;

    let mut bytes = Vec::new();
    use std::io::Read;
    img_resp
        .into_reader()
        .take(2 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Erro lendo PNG do avatar: {}", e))?;

    if bytes.len() < 32 {
        return Err("PNG de avatar vazio.".to_string());
    }
    Ok(bytes)
}

#[derive(Debug, Deserialize)]
struct ClientVersionResponse {
    #[serde(rename = "clientVersionUpload")]
    client_version_upload: Option<String>,
}

/// Queries Roblox's official client-version endpoint to detect when the local client is outdated
/// (which causes Roblox Error 280 when launching RobloxPlayerBeta.exe directly).
pub fn fetch_latest_roblox_client_version() -> Result<String, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .build();
    let resp: ClientVersionResponse = agent
        .get("https://clientsettings.roblox.com/v2/client-version/WindowsPlayer")
        .set("User-Agent", "Roblox/WinInet")
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Falha ao consultar versão atual do Roblox: {}", e))?
        .into_json()
        .map_err(|e| format!("Resposta inválida de versão do Roblox: {}", e))?;

    resp.client_version_upload
        .filter(|s| s.starts_with("version-"))
        .ok_or_else(|| "Versão atual do Roblox não retornada.".to_string())
}
