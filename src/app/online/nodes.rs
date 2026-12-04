//! 联机节点检查：格式校验 + TCP 可达性（对齐原版 check_online_nodes）。
//! UDP/TXT 等协议在没有 EasyTier 握手时无法可靠探测，统一标为 unchecked。

use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub(crate) struct OnlineNodeCheck {
    pub(crate) node: String,
    pub(crate) status: &'static str,
    pub(crate) latency_ms: Option<u64>,
}

fn failure(node: String, status: &'static str, _detail: impl Into<String>) -> OnlineNodeCheck {
    OnlineNodeCheck {
        node,
        status,
        latency_ms: None,
    }
}

struct Target {
    host: String,
    port: u16,
    probe: bool,
}

fn parse_target(node: &str) -> Result<Target, OnlineNodeCheck> {
    let trimmed = node.trim();
    if trimmed.is_empty() {
        return Err(failure(node.to_string(), "invalid", "empty"));
    }
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return Err(failure(node.to_string(), "invalid", "invalid url"));
    };
    let scheme = scheme.to_ascii_lowercase();
    if !matches!(
        scheme.as_str(),
        "tcp"
            | "udp"
            | "ring"
            | "wg"
            | "ws"
            | "wss"
            | "http"
            | "https"
            | "quic"
            | "faketcp"
            | "txt"
    ) {
        return Err(failure(
            node.to_string(),
            "invalid",
            format!("unsupported scheme: {scheme}"),
        ));
    }
    if rest.is_empty() {
        return Err(failure(node.to_string(), "invalid", "missing host"));
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let path = rest
        .split_once('/')
        .map(|(_, path)| format!("/{path}"))
        .unwrap_or_default();
    if matches!(scheme.as_str(), "http" | "https" | "ws" | "wss") && path.contains("webconsole") {
        return Err(failure(
            node.to_string(),
            "not_node",
            "looks like a web console",
        ));
    }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let Some((host, tail)) = stripped.split_once(']') else {
            return Err(failure(node.to_string(), "invalid", "missing host"));
        };
        let port = tail
            .strip_prefix(':')
            .and_then(|port| port.parse::<u16>().ok());
        (host.to_string(), port)
    } else if let Some((host, port)) = authority.rsplit_once(':') {
        if port.chars().all(|c| c.is_ascii_digit()) {
            (host.to_string(), port.parse::<u16>().ok())
        } else {
            (authority.to_string(), None)
        }
    } else {
        (authority.to_string(), None)
    };
    if host.is_empty() {
        return Err(failure(node.to_string(), "invalid", "missing host"));
    }
    let default_port = match scheme.as_str() {
        "tcp" => 11010,
        "ws" | "http" => 80,
        "wss" | "https" => 443,
        _ => 0,
    };
    let probe = matches!(scheme.as_str(), "tcp" | "ws" | "wss" | "http" | "https");
    if !probe {
        return Err(failure(
            node.to_string(),
            "unchecked",
            "protocol cannot be probed without an EasyTier handshake",
        ));
    }
    Ok(Target {
        host,
        port: port.unwrap_or(default_port),
        probe,
    })
}

fn check_node(node: String) -> OnlineNodeCheck {
    let target = match parse_target(&node) {
        Ok(target) => target,
        Err(result) => return result,
    };
    if !target.probe {
        return failure(node, "unchecked", "not probeable");
    }
    let started = Instant::now();
    let addresses = match (target.host.as_str(), target.port).to_socket_addrs() {
        Ok(addresses) => addresses.collect::<Vec<_>>(),
        Err(error) => return failure(node, "unreachable", error.to_string()),
    };
    if addresses.is_empty() {
        return failure(node, "unreachable", "dns returned no address");
    }
    let mut last_error = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, Duration::from_secs(3)) {
            Ok(_) => {
                return OnlineNodeCheck {
                    node,
                    status: "ok",
                    latency_ms: Some(started.elapsed().as_millis() as u64),
                };
            }
            Err(error) => last_error = Some(error),
        }
    }
    failure(
        node,
        "unreachable",
        last_error
            .map(|error| error.to_string())
            .unwrap_or_else(|| "timeout".to_string()),
    )
}

pub(crate) fn check_nodes(nodes: &[String]) -> Vec<OnlineNodeCheck> {
    let mut handles = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().cloned().enumerate() {
        handles.push(std::thread::spawn(move || (index, check_node(node))));
    }
    let mut results: Vec<Option<OnlineNodeCheck>> = vec![None; nodes.len()];
    for handle in handles {
        if let Ok((index, result)) = handle.join() {
            results[index] = Some(result);
        }
    }
    results.into_iter().flatten().collect()
}

use gpui_kit::*;

use crate::app::Shell;

impl Shell {
    pub(crate) fn check_online_nodes(&mut self, cx: &mut Context<Self>) {
        if self.online_checking || self.settings.online.nodes.is_empty() {
            return;
        }
        self.online_checking = true;
        self.online_checks.clear();
        cx.notify();
        let nodes = self.settings.online.nodes.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(check_nodes(&nodes));
        });
        cx.spawn(async move |this, cx| {
            let results = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.online_checking = false;
                this.online_checks = results;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Shell {
    pub(crate) fn persist_online_config(&self) {
        let nodes = self
            .settings
            .online
            .nodes
            .iter()
            .map(|node| node.trim().to_string())
            .filter(|node| !node.is_empty())
            .collect();
        let config = elytra_domain::config::online::OnlineConfig {
            public_nodes: nodes,
            advertise_motd: Some(self.settings.online.broadcast.trim().to_string())
                .filter(|text| !text.is_empty()),
            nickname: Some(self.settings.online.nickname.trim().to_string())
                .filter(|text| !text.is_empty()),
            allow_relay: self.settings.online.allow_relay,
        };
        let _ = elytra_domain::persist::save_online_config(&config);
    }
}
