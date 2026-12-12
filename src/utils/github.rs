use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubAuthState {
    pub signed_in: bool,
    pub username: String,
    pub display_name: String,
    pub avatar_url: String,
    pub profile_url: String,
    pub auth_source: String, // "gh-cli" | "saved-token" | "env-token" | "git-credential" | "none"
    pub has_gh_cli: bool,
    pub has_git: bool,
    pub git_user_name: String,
    pub git_user_email: String,
    pub ssh_keys: Vec<String>,
    pub public_repos: u64,
    pub scopes: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SavedGitHubFile {
    token: String,
    username: String,
    display_name: String,
    avatar_url: String,
    profile_url: String,
    public_repos: u64,
    scopes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitChangedFile {
    pub status: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitRepoStatus {
    pub is_repo: bool,
    pub repo_root: String,
    pub branch: String,
    pub remote_name: String,
    pub remote_url: String,
    pub github_slug: String,
    pub ahead: i32,
    pub behind: i32,
    pub changed_files: Vec<GitChangedFile>,
    pub branches: Vec<String>,
    pub recent_commits: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubRepoSummary {
    pub full_name: String,
    pub name: String,
    pub description: String,
    pub private_repo: bool,
    pub stargazers_count: u64,
    pub default_branch: String,
    pub html_url: String,
    pub clone_url: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubReleaseSummary {
    pub tag_name: String,
    pub name: String,
    pub published_at: String,
    pub prerelease: bool,
    pub draft: bool,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubWorkflowRunSummary {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: String,
    pub head_branch: String,
    pub html_url: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubIssueSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub is_pr: bool,
    pub user: String,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubRepoDetails {
    pub slug: String,
    pub releases: Vec<GitHubReleaseSummary>,
    pub workflow_runs: Vec<GitHubWorkflowRunSummary>,
    pub issues: Vec<GitHubIssueSummary>,
    pub error: String,
}

fn github_config_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("org", "kaal", "file-explorer")
        .map(|d| d.config_dir().join("github.json"))
}

fn load_saved_file() -> Option<SavedGitHubFile> {
    let path = github_config_path()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<SavedGitHubFile>(&raw).ok()
}

fn write_saved_file(data: &SavedGitHubFile) -> Result<(), String> {
    let path = github_config_path().ok_or_else(|| "Unable to resolve config dir".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let raw = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(&path, raw).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn extract_github_slug(remote_url: &str) -> String {
    let trimmed = remote_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    let path_part = if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
        rest
    } else if let Some(idx) = trimmed.find("github.com/") {
        &trimmed[idx + "github.com/".len()..]
    } else if let Some(idx) = trimmed.find("github.com:") {
        &trimmed[idx + "github.com:".len()..]
    } else {
        return String::new();
    };
    let clean = path_part.trim_end_matches(".git").trim_matches('/');
    let mut parts = clean.split('/');
    match (parts.next(), parts.next()) {
        (Some(owner), Some(repo)) if !owner.is_empty() && !repo.is_empty() => {
            format!("{}/{}", owner, repo)
        }
        _ => String::new(),
    }
}

pub fn normalize_clone_url(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("git@")
        || trimmed.starts_with("ssh://")
    {
        return trimmed.to_string();
    }
    let slug = trimmed.trim_matches('/').trim_end_matches(".git");
    if slug.contains('/') {
        format!("https://github.com/{}.git", slug)
    } else {
        trimmed.to_string()
    }
}

fn tool_exists(bin: &str) -> bool {
    Command::new(bin)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn read_git_config(key: &str) -> String {
    Command::new("git")
        .args(["config", "--get", key])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn list_ssh_pub_keys() -> Vec<String> {
    let Some(user_dirs) = directories::UserDirs::new() else {
        return Vec::new();
    };
    let ssh_dir = user_dirs.home_dir().join(".ssh");
    let Ok(rd) = fs::read_dir(ssh_dir) else {
        return Vec::new();
    };
    let mut keys = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".pub") {
            keys.push(name);
        }
    }
    keys.sort();
    keys
}

/// Fast local-only check reading ~/.config/gh/hosts.yml so startup never blocks on network/subprocesses
fn parse_gh_hosts_username() -> String {
    let Some(user_dirs) = directories::UserDirs::new() else {
        return String::new();
    };
    let candidates = [
        user_dirs.home_dir().join(".config/gh/hosts.yml"),
        user_dirs
            .home_dir()
            .join("AppData/Roaming/GitHub CLI/hosts.yml"),
    ];
    for p in &candidates {
        if let Ok(raw) = fs::read_to_string(p) {
            let mut in_github = false;
            for line in raw.lines() {
                let trim = line.trim();
                if line.starts_with("github.com:") {
                    in_github = true;
                    continue;
                }
                if !line.starts_with(' ') && !line.starts_with('\t') && !trim.is_empty() {
                    in_github = false;
                }
                if in_github && trim.starts_with("user:") {
                    return trim.trim_start_matches("user:").trim().to_string();
                }
            }
        }
    }
    String::new()
}

fn read_gh_cli_token() -> Option<String> {
    let out = Command::new("gh")
        .args(["auth", "token", "--hostname", "github.com"])
        .output()
        .ok()?;
    if out.status.success() {
        let tok = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !tok.is_empty() {
            return Some(tok);
        }
    }
    None
}

fn resolve_active_token() -> Option<(String, &'static str)> {
    if let Ok(tok) = std::env::var("GITHUB_TOKEN") {
        if !tok.trim().is_empty() {
            return Some((tok.trim().to_string(), "env-token"));
        }
    }
    if let Ok(tok) = std::env::var("GH_TOKEN") {
        if !tok.trim().is_empty() {
            return Some((tok.trim().to_string(), "env-token"));
        }
    }
    if let Some(saved) = load_saved_file() {
        if !saved.token.trim().is_empty() {
            return Some((saved.token, "saved-token"));
        }
    }
    if let Some(tok) = read_gh_cli_token() {
        return Some((tok, "gh-cli"));
    }
    None
}

/// Fast local auto-detection (non-blocking for startup UI badge)
pub fn quick_auth_state() -> GitHubAuthState {
    let mut state = GitHubAuthState {
        has_gh_cli: tool_exists("gh"),
        has_git: tool_exists("git"),
        git_user_name: read_git_config("user.name"),
        git_user_email: read_git_config("user.email"),
        ssh_keys: list_ssh_pub_keys(),
        ..Default::default()
    };

    if let Some(saved) = load_saved_file() {
        if !saved.token.trim().is_empty() {
            state.signed_in = true;
            state.username = saved.username;
            state.display_name = saved.display_name;
            state.avatar_url = saved.avatar_url;
            state.profile_url = saved.profile_url;
            state.public_repos = saved.public_repos;
            state.scopes = saved.scopes;
            state.auth_source = "saved-token".to_string();
            state.message = if state.username.is_empty() {
                "Signed in with saved GitHub token".to_string()
            } else {
                format!("Auto signed in as @{} (saved token)", state.username)
            };
            return state;
        }
    }

    if std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .is_some()
        || std::env::var("GH_TOKEN")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .is_some()
    {
        state.signed_in = true;
        state.auth_source = "env-token".to_string();
        state.username = state.git_user_name.clone();
        state.message = "Auto signed in via environment token".to_string();
        return state;
    }

    let gh_user = parse_gh_hosts_username();
    if !gh_user.is_empty() {
        state.signed_in = true;
        state.username = gh_user.clone();
        state.profile_url = format!("https://github.com/{}", gh_user);
        state.auth_source = "gh-cli".to_string();
        state.message = format!("Auto signed in as @{} via GitHub CLI", gh_user);
        return state;
    }

    state.auth_source = "none".to_string();
    state.message = "Not signed in to GitHub yet".to_string();
    state
}

fn github_api_request(
    method: &str,
    endpoint_or_url: &str,
    token: Option<&str>,
    json_body: Option<&str>,
) -> Result<(u16, String, String), String> {
    let url = if endpoint_or_url.starts_with("https://") {
        endpoint_or_url.to_string()
    } else {
        format!("https://api.github.com{}", endpoint_or_url)
    };

    // Prefer `gh api` when user has no explicit override token or if curl isn't desired
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "-X",
        method,
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: KaaL-File-Explorer/2.1",
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
        "-D",
        "-",
        &url,
    ]);
    if let Some(tok) = token {
        if !tok.trim().is_empty() {
            cmd.args(["-H", &format!("Authorization: Bearer {}", tok.trim())]);
        }
    }
    if let Some(body) = json_body {
        cmd.args(["-H", "Content-Type: application/json", "-d", body]);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to execute curl for GitHub API: {}", e))?;
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() && raw.trim().is_empty() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    // Split HTTP response headers and JSON body (`-D -` puts headers before `\r\n\r\n`)
    let (headers, body) = if let Some(idx) = raw.rfind("\r\n\r\n") {
        (&raw[..idx], raw[idx + 4..].to_string())
    } else if let Some(idx) = raw.rfind("\n\n") {
        (&raw[..idx], raw[idx + 2..].to_string())
    } else {
        ("", raw)
    };

    let status_code = headers
        .lines()
        .filter(|l| l.starts_with("HTTP/"))
        .last()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(if out.status.success() { 200 } else { 500 });

    let scopes = headers
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("x-oauth-scopes:"))
        .map(|l| {
            l.split_once(':')
                .map(|x| x.1.trim())
                .unwrap_or("")
                .to_string()
        })
        .unwrap_or_default();

    Ok((status_code, body, scopes))
}

/// Full auto sign-in discovery + online GitHub `/user` verification
pub fn auto_detect_and_verify() -> GitHubAuthState {
    let mut state = quick_auth_state();
    let Some((token, source)) = resolve_active_token() else {
        return state;
    };

    state.auth_source = source.to_string();
    match github_api_request("GET", "/user", Some(&token), None) {
        Ok((200, body, scopes)) => {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                let login = v
                    .get("login")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = v
                    .get("name")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let avatar = v
                    .get("avatar_url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let html = v
                    .get("html_url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let repos = v.get("public_repos").and_then(|x| x.as_u64()).unwrap_or(0);

                state.signed_in = true;
                state.username = login.clone();
                state.display_name = name.clone();
                state.avatar_url = avatar.clone();
                state.profile_url = html.clone();
                state.public_repos = repos;
                state.scopes = scopes.clone();
                state.message = format!("Auto signed in as @{} ({})", login, source);

                if source == "saved-token" {
                    let _ = write_saved_file(&SavedGitHubFile {
                        token,
                        username: login,
                        display_name: name,
                        avatar_url: avatar,
                        profile_url: html,
                        public_repos: repos,
                        scopes,
                    });
                }
            }
        }
        Ok((code, body, _)) => {
            state.message = format!(
                "Token present ({}), GitHub API HTTP {}: {}",
                source,
                code,
                serde_json::from_str::<serde_json::Value>(&body)
                    .ok()
                    .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
                    .unwrap_or_else(|| "Unable to verify online".to_string())
            );
        }
        Err(e) => {
            state.message = format!("Local auth detected ({}); offline check: {}", source, e);
        }
    }
    state
}

pub fn sign_in_with_token(raw_token: &str) -> GitHubAuthState {
    let tok = raw_token.trim().to_string();
    if tok.is_empty() {
        let mut st = quick_auth_state();
        st.message = "Please enter a non-empty GitHub Personal Access Token".to_string();
        return st;
    }

    match github_api_request("GET", "/user", Some(&tok), None) {
        Ok((200, body, scopes)) => {
            let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            let login = v
                .get("login")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let name = v
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let avatar = v
                .get("avatar_url")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let html = v
                .get("html_url")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let repos = v.get("public_repos").and_then(|x| x.as_u64()).unwrap_or(0);

            let saved = SavedGitHubFile {
                token: tok.clone(),
                username: login.clone(),
                display_name: name.clone(),
                avatar_url: avatar.clone(),
                profile_url: html.clone(),
                public_repos: repos,
                scopes: scopes.clone(),
            };
            let save_err = write_saved_file(&saved).err();

            // Optionally configure `gh` CLI git credential integration if gh is available
            if tool_exists("gh") {
                if let Ok(mut child) = Command::new("gh")
                    .args(["auth", "login", "--hostname", "github.com", "--with-token"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    if let Some(mut stdin) = child.stdin.take() {
                        use std::io::Write;
                        let _ = stdin.write_all(tok.as_bytes());
                    }
                    let _ = child.wait();
                    let _ = Command::new("gh")
                        .args(["auth", "setup-git"])
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
            }

            let mut state = quick_auth_state();
            state.signed_in = true;
            state.username = login.clone();
            state.display_name = name;
            state.avatar_url = avatar;
            state.profile_url = html;
            state.public_repos = repos;
            state.scopes = scopes;
            state.auth_source = "saved-token".to_string();
            state.message = if let Some(e) = save_err {
                format!("Signed in as @{} (warning saving config: {})", login, e)
            } else {
                format!(
                    "Signed in cleanly as @{} & configured GitHub integration",
                    login
                )
            };
            state
        }
        Ok((code, body, _)) => {
            let mut st = quick_auth_state();
            let api_msg = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
                .unwrap_or(body);
            st.message = format!("Token rejected (HTTP {}): {}", code, api_msg);
            st
        }
        Err(e) => {
            let mut st = quick_auth_state();
            st.message = format!("Network error verifying token: {}", e);
            st
        }
    }
}

pub fn trigger_browser_sign_in() -> String {
    if tool_exists("gh") {
        // Launch interactive web flow via system terminal or detached gh auth login -w
        let url = "https://github.com/login/device";
        if let Ok(mut child) = Command::new("gh")
            .args([
                "auth",
                "login",
                "-h",
                "github.com",
                "-p",
                "https",
                "-w",
                "-s",
                "repo,workflow,gist,read:org",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            std::thread::sleep(std::time::Duration::from_millis(900));
            let _ = child.try_wait();
            return format!(
                "Browser GitHub OAuth flow started via `gh auth login -w` (device page: {}). Complete authorization in browser, then click 'Auto-Detect Sign-In'.",
                url
            );
        }
    }
    let token_url = "https://github.com/settings/tokens/new?description=KaaL%20File%20Explorer&scopes=repo,workflow,gist,read:org";
    let _ = open_url_in_browser(token_url);
    format!(
        "Opened GitHub Token page in your browser ({}). Generate & paste the token to sign in.",
        token_url
    )
}

pub fn sign_out() -> GitHubAuthState {
    if let Some(path) = github_config_path() {
        let _ = fs::remove_file(path);
    }
    let mut state = quick_auth_state();
    if state.auth_source == "gh-cli" {
        state.message = "Cleared KaaL saved token. System GitHub CLI (`gh`) remains active unless you run `gh auth logout`.".to_string();
    } else {
        state.signed_in = false;
        state.username.clear();
        state.auth_source = "none".to_string();
        state.message = "Signed out of KaaL GitHub token".to_string();
    }
    state
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    if url.trim().is_empty() {
        return Err("Empty URL".to_string());
    }
    #[cfg(target_os = "linux")]
    let res = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let res = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let res = Command::new("cmd").args(["/C", "start", "", url]).spawn();

    res.map(|_| ()).map_err(|e| e.to_string())
}

fn run_git_command(dir_path: &Path, args: &[&str], inject_auth: bool) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    cmd.current_dir(dir_path);

    if inject_auth {
        if let Some((token, _)) = resolve_active_token() {
            let encoded = base64_encode(format!("x-access-token:{}", token).as_bytes());
            cmd.args([
                "-c",
                &format!(
                    "http.https://github.com/.extraheader=AUTHORIZATION: basic {}",
                    encoded
                ),
            ]);
        }
    }

    cmd.args(args);
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to invoke git: {}", e))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let combined = format!("{}\n{}", stdout.trim(), stderr.trim())
        .trim()
        .to_string();
    if out.status.success() {
        Ok(if combined.is_empty() {
            "OK".to_string()
        } else {
            combined
        })
    } else {
        Err(if combined.is_empty() {
            format!("git exited with status {:?}", out.status.code())
        } else {
            combined
        })
    }
}

pub fn parse_porcelain_lines(raw: &str) -> Vec<GitChangedFile> {
    let mut files = Vec::new();
    for line in raw.lines() {
        if line.len() >= 4 {
            let status = line[..2].trim().to_string();
            let path = line[3..].trim().to_string();
            files.push(GitChangedFile {
                status: if status.is_empty() {
                    "M".to_string()
                } else {
                    status
                },
                path,
            });
        }
    }
    files
}

pub fn inspect_git_repo(dir_path: &str) -> GitRepoStatus {
    let target = Path::new(dir_path);
    if !target.exists() {
        return GitRepoStatus::default();
    }

    let Ok(root_out) = run_git_command(target, &["rev-parse", "--show-toplevel"], false) else {
        return GitRepoStatus::default();
    };
    let repo_root = root_out.lines().next().unwrap_or("").trim().to_string();
    if repo_root.is_empty() {
        return GitRepoStatus::default();
    }
    let root_p = Path::new(&repo_root);

    let branch = run_git_command(root_p, &["rev-parse", "--abbrev-ref", "HEAD"], false)
        .unwrap_or_else(|_| "main".to_string());

    let remote_name = run_git_command(root_p, &["remote"], false)
        .ok()
        .and_then(|r| r.lines().next().map(|s| s.trim().to_string()))
        .unwrap_or_default();

    let remote_url = if !remote_name.is_empty() {
        run_git_command(root_p, &["remote", "get-url", &remote_name], false).unwrap_or_default()
    } else {
        String::new()
    };

    let github_slug = extract_github_slug(&remote_url);

    let mut ahead = 0;
    let mut behind = 0;
    if let Ok(ab) = run_git_command(
        root_p,
        &["rev-list", "--left-right", "--count", "@{upstream}...HEAD"],
        false,
    ) {
        let nums: Vec<i32> = ab
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();
        if nums.len() == 2 {
            behind = nums[0];
            ahead = nums[1];
        }
    }

    let porcelain =
        run_git_command(root_p, &["status", "--porcelain=v1"], false).unwrap_or_default();
    let changed_files = parse_porcelain_lines(&porcelain);

    let branches: Vec<String> =
        run_git_command(root_p, &["branch", "--format=%(refname:short)"], false)
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

    let recent_commits: Vec<String> =
        run_git_command(root_p, &["log", "-n", "12", "--oneline"], false)
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

    GitRepoStatus {
        is_repo: true,
        repo_root,
        branch,
        remote_name,
        remote_url,
        github_slug,
        ahead,
        behind,
        changed_files,
        branches,
        recent_commits,
    }
}

pub fn git_init_repo(dir_path: &str) -> String {
    let p = Path::new(dir_path);
    match run_git_command(p, &["init", "-b", "main"], false) {
        Ok(msg) => format!("Initialized Git repository in {}: {}", dir_path, msg),
        Err(_) => match run_git_command(p, &["init"], false) {
            Ok(msg) => format!("Initialized Git repository in {}: {}", dir_path, msg),
            Err(e) => format!("Failed to initialize Git repo: {}", e),
        },
    }
}

pub fn git_stage_and_commit(dir_path: &str, message: &str) -> String {
    let msg = message.trim();
    if msg.is_empty() {
        return "Commit message cannot be empty".to_string();
    }
    let p = Path::new(dir_path);
    if let Err(e) = run_git_command(p, &["add", "-A"], false) {
        return format!("git add failed: {}", e);
    }
    match run_git_command(p, &["commit", "-m", msg], false) {
        Ok(out) => format!("Committed cleanly:\n{}", out),
        Err(e) => format!("Commit failed: {}", e),
    }
}

pub fn git_pull(dir_path: &str) -> String {
    let p = Path::new(dir_path);
    match run_git_command(p, &["pull", "--rebase"], true) {
        Ok(out) => format!("Pull succeeded:\n{}", out),
        Err(e) => format!("Pull failed: {}", e),
    }
}

pub fn git_push(dir_path: &str, include_tags: bool) -> String {
    let p = Path::new(dir_path);
    let status = inspect_git_repo(dir_path);
    let branch = if status.branch.is_empty() {
        "main".to_string()
    } else {
        status.branch
    };
    let remote = if status.remote_name.is_empty() {
        "origin".to_string()
    } else {
        status.remote_name
    };
    let has_upstream =
        run_git_command(p, &["rev-parse", "--abbrev-ref", "@{upstream}"], false).is_ok();
    let res = if has_upstream {
        if include_tags {
            run_git_command(p, &["push", "--follow-tags"], true)
        } else {
            run_git_command(p, &["push"], true)
        }
    } else if include_tags {
        run_git_command(p, &["push", "-u", &remote, &branch, "--follow-tags"], true)
    } else {
        run_git_command(p, &["push", "-u", &remote, &branch], true)
    };

    match res {
        Ok(out) => format!("Push succeeded:\n{}", out),
        Err(e) => format!("Push failed: {}", e),
    }
}

pub fn git_checkout_branch(dir_path: &str, branch: &str, create: bool) -> String {
    let b = branch.trim();
    if b.is_empty() {
        return "Branch name cannot be empty".to_string();
    }
    let p = Path::new(dir_path);
    let res = if create {
        run_git_command(p, &["checkout", "-b", b], false)
    } else {
        run_git_command(p, &["checkout", b], false)
    };
    match res {
        Ok(out) => format!("Switched to branch '{}': {}", b, out),
        Err(e) => format!("Branch checkout failed: {}", e),
    }
}

pub fn clone_repository(url_or_slug: &str, target_parent_dir: &str) -> Result<String, String> {
    let url = normalize_clone_url(url_or_slug);
    if url.is_empty() {
        return Err("Enter a GitHub owner/repo or repository URL".to_string());
    }
    let parent = Path::new(target_parent_dir);
    if !parent.is_dir() {
        return Err(format!(
            "Destination folder does not exist: {}",
            target_parent_dir
        ));
    }
    run_git_command(parent, &["clone", &url], true)
}

pub fn list_repositories(query: &str) -> Vec<GitHubRepoSummary> {
    let tok = resolve_active_token().map(|x| x.0);
    let q = query.trim();

    let endpoint = if !q.is_empty() && tok.is_none() {
        let encoded = q.replace(' ', "+");
        format!("/search/repositories?q={}&sort=stars&per_page=30", encoded)
    } else if tok.is_some() {
        "/user/repos?sort=updated&per_page=50&affiliation=owner,collaborator,organization_member"
            .to_string()
    } else {
        "/users/Kaal581993/repos?sort=updated&per_page=30".to_string()
    };

    let Ok((200, body, _)) = github_api_request("GET", &endpoint, tok.as_deref(), None) else {
        return Vec::new();
    };

    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
    let arr_opt = if let Some(arr) = parsed.as_array() {
        Some(arr.as_slice())
    } else {
        parsed
            .get("items")
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
    };
    let Some(items) = arr_opt else {
        return Vec::new();
    };

    let q_low = q.to_lowercase();
    items
        .iter()
        .filter_map(|v| {
            let full_name = v.get("full_name")?.as_str()?.to_string();
            let name = v
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let description = v
                .get("description")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if !q_low.is_empty()
                && !full_name.to_lowercase().contains(&q_low)
                && !description.to_lowercase().contains(&q_low)
            {
                return None;
            }
            Some(GitHubRepoSummary {
                full_name,
                name,
                description,
                private_repo: v.get("private").and_then(|x| x.as_bool()).unwrap_or(false),
                stargazers_count: v
                    .get("stargazers_count")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0),
                default_branch: v
                    .get("default_branch")
                    .and_then(|x| x.as_str())
                    .unwrap_or("main")
                    .to_string(),
                html_url: v
                    .get("html_url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                clone_url: v
                    .get("clone_url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                updated_at: v
                    .get("updated_at")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect()
}

pub fn create_github_repo(
    dir_path: &str,
    name: &str,
    description: &str,
    is_private: bool,
    push_current: bool,
) -> String {
    let repo_name = name.trim();
    if repo_name.is_empty() {
        return "Repository name cannot be empty".to_string();
    }
    let Some((token, _)) = resolve_active_token() else {
        return "Please sign in to GitHub first before creating a repository".to_string();
    };

    let payload = serde_json::json!({
        "name": repo_name,
        "description": description.trim(),
        "private": is_private,
    })
    .to_string();

    match github_api_request("POST", "/user/repos", Some(&token), Some(&payload)) {
        Ok((201 | 200, body, _)) => {
            let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            let clone_url = v
                .get("clone_url")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let html_url = v
                .get("html_url")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();

            if push_current && !dir_path.trim().is_empty() && !clone_url.is_empty() {
                let p = Path::new(dir_path);
                if !inspect_git_repo(dir_path).is_repo {
                    let _ = git_init_repo(dir_path);
                    let _ = run_git_command(p, &["add", "-A"], false);
                    let _ = run_git_command(p, &["commit", "-m", "Initial commit"], false);
                }
                let _ = run_git_command(p, &["remote", "remove", "origin"], false);
                let _ = run_git_command(p, &["remote", "add", "origin", &clone_url], false);
                let push_res = git_push(dir_path, false);
                return format!("Created GitHub repo {}\n{}", html_url, push_res);
            }
            format!("Created GitHub repository: {}", html_url)
        }
        Ok((code, body, _)) => format!("GitHub create repo failed (HTTP {}): {}", code, body),
        Err(e) => format!("Failed to create GitHub repo: {}", e),
    }
}

pub fn fetch_repo_details(slug: &str) -> GitHubRepoDetails {
    let clean = slug.trim();
    if clean.is_empty() || !clean.contains('/') {
        return GitHubRepoDetails {
            error: "No GitHub repository slug (owner/repo) detected".to_string(),
            ..Default::default()
        };
    }

    let tok = resolve_active_token().map(|x| x.0);
    let mut details = GitHubRepoDetails {
        slug: clean.to_string(),
        ..Default::default()
    };

    if let Ok((200, body, _)) = github_api_request(
        "GET",
        &format!("/repos/{}/releases?per_page=10", clean),
        tok.as_deref(),
        None,
    ) {
        if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&body) {
            details.releases = arr
                .into_iter()
                .map(|v| GitHubReleaseSummary {
                    tag_name: v
                        .get("tag_name")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    name: v
                        .get("name")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    published_at: v
                        .get("published_at")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    prerelease: v
                        .get("prerelease")
                        .and_then(|x| x.as_bool())
                        .unwrap_or(false),
                    draft: v.get("draft").and_then(|x| x.as_bool()).unwrap_or(false),
                    html_url: v
                        .get("html_url")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                })
                .collect();
        }
    }

    if let Ok((200, body, _)) = github_api_request(
        "GET",
        &format!("/repos/{}/actions/runs?per_page=10", clean),
        tok.as_deref(),
        None,
    ) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(arr) = v.get("workflow_runs").and_then(|x| x.as_array()) {
                details.workflow_runs = arr
                    .iter()
                    .map(|r| GitHubWorkflowRunSummary {
                        id: r.get("id").and_then(|x| x.as_u64()).unwrap_or(0),
                        name: r
                            .get("name")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        status: r
                            .get("status")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        conclusion: r
                            .get("conclusion")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        head_branch: r
                            .get("head_branch")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        html_url: r
                            .get("html_url")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        created_at: r
                            .get("created_at")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                    .collect();
            }
        }
    }

    if let Ok((200, body, _)) = github_api_request(
        "GET",
        &format!("/repos/{}/issues?state=open&per_page=15", clean),
        tok.as_deref(),
        None,
    ) {
        if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&body) {
            details.issues = arr
                .into_iter()
                .map(|i| GitHubIssueSummary {
                    number: i.get("number").and_then(|x| x.as_u64()).unwrap_or(0),
                    title: i
                        .get("title")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    state: i
                        .get("state")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    is_pr: i.get("pull_request").is_some(),
                    user: i
                        .get("user")
                        .and_then(|u| u.get("login"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    html_url: i
                        .get("html_url")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                })
                .collect();
        }
    }

    details
}

pub fn publish_github_release(
    dir_path: &str,
    slug: &str,
    tag: &str,
    title: &str,
    notes: &str,
    prerelease: bool,
) -> String {
    let clean_slug = slug.trim();
    let clean_tag = tag.trim();
    if clean_slug.is_empty() || clean_tag.is_empty() {
        return "Both repository (owner/repo) and release tag are required".to_string();
    }
    let Some((token, _)) = resolve_active_token() else {
        return "Please sign in to GitHub first before publishing a release".to_string();
    };

    // Create & push annotated Git tag if active folder belongs to this repository
    if !dir_path.trim().is_empty() && inspect_git_repo(dir_path).is_repo {
        let p = Path::new(dir_path);
        let _ = run_git_command(
            p,
            &[
                "tag",
                "-a",
                clean_tag,
                "-m",
                &format!("Release {}", clean_tag),
            ],
            false,
        );
        let _ = run_git_command(p, &["push", "origin", clean_tag], true);
    }

    let rel_title = if title.trim().is_empty() {
        clean_tag
    } else {
        title.trim()
    };
    let payload = serde_json::json!({
        "tag_name": clean_tag,
        "name": rel_title,
        "body": notes,
        "prerelease": prerelease,
        "generate_release_notes": notes.trim().is_empty(),
    })
    .to_string();

    match github_api_request(
        "POST",
        &format!("/repos/{}/releases", clean_slug),
        Some(&token),
        Some(&payload),
    ) {
        Ok((201 | 200, body, _)) => {
            let url = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("html_url").and_then(|x| x.as_str()).map(String::from))
                .unwrap_or_else(|| {
                    format!(
                        "https://github.com/{}/releases/tag/{}",
                        clean_slug, clean_tag
                    )
                });
            format!("Published GitHub Release {}: {}", clean_tag, url)
        }
        Ok((code, body, _)) => format!("Failed to publish release (HTTP {}): {}", code, body),
        Err(e) => format!("Release creation error: {}", e),
    }
}

pub fn create_github_issue(slug: &str, title: &str, body_text: &str) -> String {
    let clean_slug = slug.trim();
    let clean_title = title.trim();
    if clean_slug.is_empty() || clean_title.is_empty() {
        return "Repository slug and issue title are required".to_string();
    }
    let Some((token, _)) = resolve_active_token() else {
        return "Please sign in to GitHub first".to_string();
    };
    let payload = serde_json::json!({
        "title": clean_title,
        "body": body_text,
    })
    .to_string();

    match github_api_request(
        "POST",
        &format!("/repos/{}/issues", clean_slug),
        Some(&token),
        Some(&payload),
    ) {
        Ok((201 | 200, body, _)) => {
            let url = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("html_url").and_then(|x| x.as_str()).map(String::from))
                .unwrap_or_default();
            format!("Created Issue: {}", url)
        }
        Ok((code, body, _)) => format!("Create issue failed (HTTP {}): {}", code, body),
        Err(e) => format!("Issue creation error: {}", e),
    }
}

pub fn create_gist_from_paths(paths: &[String], description: &str, public_gist: bool) -> String {
    let Some((token, _)) = resolve_active_token() else {
        return "Please sign in to GitHub first before creating a Gist".to_string();
    };
    let mut files_map: HashMap<String, serde_json::Value> = HashMap::new();
    for raw in paths {
        let p = Path::new(raw.trim());
        if !p.is_file() {
            continue;
        }
        if let Ok(content) = fs::read_to_string(p) {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                files_map.insert(name.to_string(), serde_json::json!({ "content": content }));
            }
        }
    }
    if files_map.is_empty() {
        return "Select one or more UTF-8 text/code files to upload as a Gist".to_string();
    }

    let payload = serde_json::json!({
        "description": description.trim(),
        "public": public_gist,
        "files": files_map,
    })
    .to_string();

    match github_api_request("POST", "/gists", Some(&token), Some(&payload)) {
        Ok((201 | 200, body, _)) => {
            let url = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("html_url").and_then(|x| x.as_str()).map(String::from))
                .unwrap_or_default();
            format!("Published Gist: {}", url)
        }
        Ok((code, body, _)) => format!("Gist upload failed (HTTP {}): {}", code, body),
        Err(e) => format!("Gist error: {}", e),
    }
}
