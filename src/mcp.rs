//! Minimal MCP (Model Context Protocol) client over stdio JSON-RPC.
//! Crater drives the Sculta engine only through this protocol.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub struct ToolReply {
    pub is_error: bool,
    pub text: String,
    pub png: Option<Vec<u8>>,
}

pub struct McpClient {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next_id: u64,
    pub server: String,
    pub tools: Vec<String>,
}

/// Where the `sculta-mcp` server lives. Checked in this order.
pub fn find_server() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "sculta-mcp.exe"
    } else {
        "sculta-mcp"
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("CRATER_MCP_PATH") {
        candidates.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(exe_name));
            candidates.push(dir.join("sculta").join(exe_name));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(exe_name));
        candidates.push(cwd.join("upstream/sculta/target/release").join(exe_name));
        candidates.push(cwd.join("dist").join(exe_name));
    }
    candidates.into_iter().find(|p| p.is_file())
}

impl McpClient {
    pub fn spawn(path: &Path) -> Result<Self, String> {
        let mut cmd = Command::new(path);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", path.display()))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let mut client = Self {
            child,
            stdin,
            out: BufReader::new(stdout),
            next_id: 1,
            server: String::new(),
            tools: Vec::new(),
        };
        let init = client.request(
            "initialize",
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "crater", "version": env!("CARGO_PKG_VERSION") }
            }),
        )?;
        let info = &init["serverInfo"];
        client.server = format!(
            "{} {}",
            info["name"].as_str().unwrap_or("sculta-mcp"),
            info["version"].as_str().unwrap_or("")
        );
        client.notify("notifications/initialized", json!({}));
        if let Ok(list) = client.request("tools/list", json!({})) {
            if let Some(arr) = list["tools"].as_array() {
                client.tools = arr
                    .iter()
                    .filter_map(|t| t["name"].as_str().map(str::to_string))
                    .collect();
            }
        }
        Ok(client)
    }

    fn notify(&mut self, method: &str, params: Value) {
        let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        let _ = writeln!(self.stdin, "{msg}");
        let _ = self.stdin.flush();
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(self.stdin, "{msg}").map_err(|e| format!("write to server: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("write to server: {e}"))?;
        let mut line = String::new();
        loop {
            line.clear();
            let n = self
                .out
                .read_line(&mut line)
                .map_err(|e| format!("read from server: {e}"))?;
            if n == 0 {
                return Err("server closed the connection".to_string());
            }
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
                continue;
            };
            if v["id"].as_u64() != Some(id) {
                continue;
            }
            if let Some(err) = v.get("error") {
                return Err(format!("MCP error: {err}"));
            }
            return Ok(v["result"].clone());
        }
    }

    pub fn call_tool(&mut self, name: &str, args: Value) -> Result<ToolReply, String> {
        let res = self.request(
            "tools/call",
            json!({ "name": name, "arguments": args }),
        )?;
        let is_error = res["isError"].as_bool().unwrap_or(false);
        let mut text = String::new();
        let mut png = None;
        if let Some(content) = res["content"].as_array() {
            for item in content {
                match item["type"].as_str() {
                    Some("text") => {
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(item["text"].as_str().unwrap_or(""));
                    }
                    Some("image") => {
                        if let Some(data) = item["data"].as_str() {
                            if let Some(bytes) = base64_decode(data) {
                                png = Some(bytes);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(ToolReply {
            is_error,
            text,
            png,
        })
    }
}

impl Drop for McpClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    }
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for c in input.bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = val(c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}
