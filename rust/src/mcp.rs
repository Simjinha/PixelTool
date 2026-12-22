//! `dot-gongbang --mcp link.json`: Claude 가 실행하는 연결 다리.
//! 표준 입력으로 MCP(JSON-RPC, 한 줄에 하나)를 받아 켜져 있는 앱에 넘겨요. 창은 띄우지 않아요.

use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

/// 아는 MCP 판(새것부터). initialize 없는 새 판을 쓰는 Claude 도 server/discover 가 실패하면 이 방식으로 돌아와요.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const GUIDE: &str = "도트 공방(픽셀 아트 편집기)에서 사용자가 보고 있는 그림에 바로 그려요. \
먼저 view_canvas 로 크기와 지금 그림을 보고, 그린 뒤에도 다시 보고 확인하세요. \
칸 좌표는 왼쪽 위가 (0,0)이고 x는 오른쪽, y는 아래로 커져요. \
그린 것은 모두 'Claude' 레이어에만 들어가고, 명령 하나가 사용자의 Ctrl+Z 한 번이에요. \
여러 칸짜리 그림은 draw_dots 의 rows 로 한꺼번에 찍는 게 가장 정확해요.";

fn tools() -> Value {
    let int = |d: &str| json!({"type": "integer", "description": d});
    let color = json!({"type": "string", "description": "#rrggbb 또는 #rrggbbaa. \"erase\"면 Claude 레이어의 그 칸을 지워요"});
    let pts = |d: &str, min: usize| json!({"type": "array", "minItems": min, "description": d, "items": {"type": "array", "items": {"type": "integer"}, "minItems": 2, "maxItems": 2}});
    let draws = json!({"readOnlyHint": false, "destructiveHint": false, "openWorldHint": false});
    json!([
        {
            "name": "view_canvas",
            "title": "지금 그림 보기",
            "description": "지금 그림을 확대한 이미지와 캔버스 크기·레이어·선택 영역·많이 쓴 색을 받아요. 빈칸은 체크무늬로, 8칸마다 파란 눈금선이 보여요(그림에는 없는 선이에요). 큰 그림은 x·y·w·h 로 일부만 보세요.",
            "inputSchema": {"type": "object", "properties": {
                "x": int("볼 곳의 왼쪽 칸"), "y": int("볼 곳의 위쪽 칸"),
                "w": int("볼 가로 칸 수"), "h": int("볼 세로 칸 수"),
                "cells": {"type": "boolean", "description": "true면 칸마다 정확한 색을 글자 표로도 받아요(4096칸까지)"}
            }},
            "annotations": {"readOnlyHint": true, "openWorldHint": false}
        },
        {
            "name": "draw_dots",
            "title": "점 찍기",
            "description": "점을 찍어요. 한 색이면 points 와 color, 여러 색 그림이면 rows 와 colors 를 쓰세요.",
            "inputSchema": {"type": "object", "properties": {
                "points": pts("찍을 칸들 [[x,y],…]", 1),
                "color": color,
                "rows": {"type": "array", "items": {"type": "string"}, "description": "글자 하나가 칸 하나인 그림. '.'와 빈칸은 건너뛰어요. 예: [\".aa.\",\"abba\"]"},
                "colors": {"type": "object", "additionalProperties": {"type": "string"}, "description": "rows 글자마다의 색. 예: {\"a\":\"#29331f\",\"b\":\"#7fa650\"}"},
                "x": int("rows 를 놓을 왼쪽 칸(기본 0)"), "y": int("rows 를 놓을 위쪽 칸(기본 0)")
            }},
            "annotations": draws
        },
        {
            "name": "draw_line",
            "title": "선 긋기",
            "description": "점들을 차례로 잇는 직선을 그어요. 끝점도 칠해요.",
            "inputSchema": {"type": "object", "properties": {
                "points": pts("이을 칸들 [[x,y],[x,y],…]", 2), "color": color,
                "size": {"type": "integer", "minimum": 1, "maximum": 64, "description": "굵기(기본 1)"}
            }, "required": ["points", "color"]},
            "annotations": draws
        },
        {
            "name": "fill",
            "title": "채우기",
            "description": "화면에 보이는 그림에서 (x,y)와 이어진 같은 색 영역을 채워요. 다른 레이어의 외곽선도 경계가 돼요.",
            "inputSchema": {"type": "object", "properties": {
                "x": int("시작 칸 x"), "y": int("시작 칸 y"), "color": color,
                "tolerance": {"type": "integer", "minimum": 0, "maximum": 255, "description": "비슷한 색도 같은 색으로 볼 정도(기본 0)"}
            }, "required": ["x", "y", "color"]},
            "annotations": draws
        }
    ])
}

/// 한 줄을 처리해요. 답이 필요 없으면 None.
fn handle(line: &str, call: &dyn Fn(&str, &Value) -> crate::link::Answer) -> Option<Value> {
    let fail = |id: Value, code: i32, m: &str| Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": m}}));
    let Ok(v) = serde_json::from_str::<Value>(line) else { return fail(Value::Null, -32700, "Parse error") };
    let Some(method) = v["method"].as_str() else { return fail(Value::Null, -32600, "Invalid Request") };
    // id 가 없으면 알림
    let id = v.get("id")?.clone();
    let p = &v["params"];
    let r = match method {
        "initialize" => {
            let ask = p["protocolVersion"].as_str().unwrap_or("");
            json!({
                "protocolVersion": VERSIONS.iter().find(|x| **x == ask).unwrap_or(&VERSIONS[0]),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": crate::link::SERVER_NAME, "title": "도트 공방", "version": env!("CARGO_PKG_VERSION")},
                "instructions": GUIDE
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let Some(name) = p["name"].as_str() else { return fail(id, -32602, "name is required") };
            if !tools().as_array().unwrap().iter().any(|t| t["name"] == name) {
                return fail(id, -32602, "Unknown tool");
            }
            let a = call(name, &p["arguments"]);
            let mut c = vec![json!({"type": "text", "text": a.text})];
            if let Some(d) = a.png {
                c.push(json!({"type": "image", "data": d, "mimeType": "image/png"}));
            }
            json!({"content": c, "isError": !a.ok})
        }
        _ => return fail(id, -32601, "Method not found"),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": r}))
}

pub fn run(link: &Path) {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(r) = handle(&line, &|t, a| crate::link::call(link, t, a)) {
            if writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::Answer;

    fn go(s: &str) -> Option<Value> {
        handle(s, &|t, a| Answer { ok: t != "fill", text: a.to_string(), png: Some("AA".into()) })
    }

    #[test]
    fn talks_mcp() {
        let r = go(r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#).unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        let r = go(r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2099-01-01"}}"#).unwrap();
        assert_eq!(r["result"]["protocolVersion"], VERSIONS[0]);
        assert!(go(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
        assert_eq!(go(r#"{"jsonrpc":"2.0","id":"a","method":"server/discover"}"#).unwrap()["error"]["code"], -32601);
        assert_eq!(go("{").unwrap()["error"]["code"], -32700);
        let r = go(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"view_canvas","arguments":{"x":1}}}"#).unwrap();
        assert_eq!(r["id"], 2);
        assert_eq!(r["result"]["isError"], false);
        assert_eq!(r["result"]["content"][0]["text"], r#"{"x":1}"#);
        assert_eq!(r["result"]["content"][1]["mimeType"], "image/png");
        let r = go(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"fill"}}"#).unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(go(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"rm"}}"#).unwrap()["error"].is_object());
    }
}
