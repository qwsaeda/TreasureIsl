//! S88/S89 资产端点数据面（从 `ui_components.rs` 抽出，守 `audit_code` 文件规模上限）：
//! 上传 / 生图 / 删除 / 换图写点。单一事实源 = `ui_manifest.json` + `asset_roles.json`。

use std::path::Path;

use serde_json::{Value, json};

use super::{
    COMPONENTS_REL, FrozenSnapshot, MANIFEST_REL, ROLES_REL, SCHEMA_SCRIPT, WORLD_COMPONENTS_REL,
    canonicalize_indent2, id_ok, read_json, run_check_script, ui_error,
};

/// S88.3：上传新图（PNG 二进制）→ 受控写点 `assets/ui/<name>.png` + `ui_manifest` 登记。
/// 安全：name 白名单 `[a-z][a-z0-9_]*`（防穿越）；PNG magic 校验；目标已存在 = 拒（防覆盖）。
/// name/role 从 query 传入（serve 解析），body = 纯 PNG 二进制（无 base64 膨胀）。
#[must_use]
pub fn handle_asset_upload(repo_root: &Path, body: &[u8], name: Option<&str>, gz: bool) -> Vec<u8> {
    // PNG magic（8 字节）
    const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    let Some(name) = name else {
        return ui_error("400: 缺 ?name=<asset_name>", "400 Bad Request", gz);
    };
    if !id_ok(name) {
        return ui_error("400: name 须 ^[a-z][a-z0-9_]*$（防路径穿越）", "400 Bad Request", gz);
    }
    if body.len() < 64 || !body.starts_with(PNG_MAGIC) {
        return ui_error("400: body 须合法 PNG（magic 校验失败）", "400 Bad Request", gz);
    }
    let rel = format!("assets/ui/{name}.png");
    let dst = repo_root.join(&rel);
    if dst.exists() {
        return ui_error("400: 资产已存在（禁覆盖，换名或先删）", "400 Bad Request", gz);
    }
    // 写盘 + ui_manifest 登记（保序 indent=2，同 save_manifest 口径）
    if std::fs::write(&dst, body).is_err() {
        return ui_error("500: 写盘失败", "500 Internal Server Error", gz);
    }
    let manifest_path = repo_root.join(MANIFEST_REL);
    let result = (|| -> Result<Vec<u8>, String> {
        let raw = std::fs::read(&manifest_path).map_err(|e| format!("读 ui_manifest 失败：{e}"))?;
        let mut doc: Value = serde_json::from_slice(&raw).map_err(|e| format!("解析失败：{e}"))?;
        let default_role = doc
            .get("roles")
            .and_then(Value::as_object)
            .and_then(|o| o.keys().next())
            .cloned()
            .unwrap_or_else(|| "background".to_owned());
        let assets = doc
            .get_mut("assets")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| "ui_manifest 缺 assets 数组".to_owned())?;
        let entry = json!({
            "name": name,
            "file": rel,
            "role": default_role,
            "params": {},
            "generated_at": chrono_like_today(),
        });
        assets.push(entry);
        let normalized =
            canonicalize_indent2(&serde_json::to_vec(&doc).map_err(|e| e.to_string())?)?;
        std::fs::write(&manifest_path, &normalized)
            .map_err(|e| format!("写 ui_manifest 失败：{e}"))?;
        Ok(normalized)
    })();
    match result {
        Ok(_) => crate::routes::json200(
            &json!({"ok":true,"name":name,"path":rel,"bytes":body.len(),
            "note":"上传登记：PNG 落盘 + ui_manifest.assets 登记（保序 indent=2）"}),
            gz,
        ),
        Err(e) => {
            let _ = std::fs::remove_file(&dst); // 登记失败回滚文件
            ui_error(&format!("500: {e}"), "500 Internal Server Error", gz)
        }
    }
}

/// S89.2：AI 生图添加——复用 `scripts/agnes_gen.py`（Agnes Image 2.5 Flash）→
/// `assets/ui/<name>.png` → 保序登记 `ui_manifest.assets`（disk↔registry 双向同步）。
/// name 白名单防穿越；size/ratio 白名单；`AGNES_API_KEY` 缺失 = 400 如实上报。
/// 保序增删 `ui_manifest.json::assets`：python 侧读原文件（保留键序/缩进）→ 增删 → 写回。
/// 不经 Rust `serde_json::Value`（其 Map 按字母序重排键 ⇒ 整文件 churn）。
#[allow(clippy::needless_raw_string_hashes)]
fn mutate_manifest_asset(repo_root: &Path, op: &str, entry: &Value) -> Result<(), String> {
    let code = r#"
import sys, json
op, payload, path = sys.argv[1], json.loads(sys.argv[2]), sys.argv[3]
with open(path, encoding='utf-8') as f:
    text = f.read()
data = json.loads(text)
line1 = text.split(chr(10))[1]
indent = len(line1) - len(line1.lstrip())
assets = data.setdefault('assets', [])
if op == 'add':
    assets[:] = [a for a in assets if a.get('name') != payload.get('name')]
    assets.append(payload)
else:
    assets[:] = [a for a in assets if a.get('name') != payload.get('name')]
with open(path, 'w', encoding='utf-8') as f:
    f.write(json.dumps(data, ensure_ascii=False, indent=indent) + chr(10))
"#;
    let out = std::process::Command::new("python3")
        .arg("-c")
        .arg(code)
        .arg(op)
        .arg(entry.to_string())
        .arg(repo_root.join(MANIFEST_REL))
        .output()
        .map_err(|e| format!("python3 spawn 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!("清单增删失败：{}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(())
}

/// 生图产物保序登记 `ui_manifest.assets`（indent=2 零 churn）。
fn register_generated_asset(
    repo_root: &Path,
    name: &str,
    rel: &str,
    prompt: &str,
) -> Result<(), String> {
    mutate_manifest_asset(
        repo_root,
        "add",
        &json!({
            "name": name, "file": rel, "role": "background", "params": {},
            "prompt": prompt, "generated_at": chrono_like_today(),
        }),
    )
}

/// `POST /api/asset/generate`：AI 生图添加（详见模块头协议）。
/// 调 `agnes_gen.py` 生图（key 从 env/.env 读）；失败返回错误串。
fn run_agnes_gen(
    repo_root: &Path,
    prompt: &str,
    size: &str,
    ratio: &str,
    out: &Path,
) -> Result<(), String> {
    let env_key = std::fs::read_to_string(repo_root.join(".env")).ok().and_then(|text| {
        text.lines().find_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (k, v) = line.split_once('=')?;
            if k.trim() == "AGNES_API_KEY" {
                Some(v.trim().trim_matches(['\'', '"']).to_owned())
            } else {
                None
            }
        })
    });
    let api_key = std::env::var("AGNES_API_KEY")
        .ok()
        .filter(|k| !k.is_empty())
        .or(env_key)
        .unwrap_or_default();
    if api_key.is_empty() {
        return Err("400: AGNES_API_KEY 未配置（项目 .env 或环境变量缺失）".to_owned());
    }
    let mut cmd = std::process::Command::new("python3");
    cmd.arg(repo_root.join("scripts/agnes_gen.py"))
        .arg("--prompt")
        .arg(prompt)
        .arg("--out")
        .arg(out)
        .arg("--size")
        .arg(size)
        .arg("--ratio")
        .arg(ratio)
        .current_dir(repo_root);
    crate::runner::apply_minimal_env(&mut cmd);
    cmd.env("AGNES_API_KEY", &api_key);
    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return Err(format!("500: spawn agnes_gen.py 失败：{e}")),
    };
    let exit = output.status.code().unwrap_or(-1);
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if exit != 0 || !out.is_file() {
        return Err(format!("500: 生图失败 exit={exit}：{combined}"));
    }
    Ok(())
}

/// `POST /api/asset/generate`：AI 生图添加（详见模块头协议）。
pub fn handle_asset_generate(repo_root: &Path, body: &[u8], gz: bool) -> Vec<u8> {
    let Ok(payload) = serde_json::from_slice::<Value>(body) else {
        return ui_error("400: body 非合法 JSON", "400 Bad Request", gz);
    };
    let Some(name) = payload.get("name").and_then(Value::as_str) else {
        return ui_error("400: 缺 name", "400 Bad Request", gz);
    };
    if !id_ok(name) {
        return ui_error("400: name 须 ^[a-z][a-z0-9_]*$（防路径穿越）", "400 Bad Request", gz);
    }
    let prompt = payload.get("prompt").and_then(Value::as_str).unwrap_or("").trim();
    if prompt.is_empty() {
        return ui_error("400: prompt 为空", "400 Bad Request", gz);
    }
    let size = payload.get("size").and_then(Value::as_str).unwrap_or("1K");
    let ratio = payload.get("ratio").and_then(Value::as_str).unwrap_or("1:1");
    if !["1K", "2K", "3K", "4K"].contains(&size) {
        return ui_error("400: size 非法（1K/2K/3K/4K）", "400 Bad Request", gz);
    }
    if !["1:1", "3:4", "4:3", "16:9", "9:16", "2:3", "3:2", "21:9"].contains(&ratio) {
        return ui_error("400: ratio 非法", "400 Bad Request", gz);
    }
    let rel = format!("assets/ui/{name}.png");
    let out = repo_root.join(&rel);
    if out.is_file() {
        return ui_error("400: 资产已存在（禁覆盖，换名或先删）", "400 Bad Request", gz);
    }
    if let Err(e) = run_agnes_gen(repo_root, prompt, size, ratio, &out) {
        return ui_error(&e, "500 Internal Server Error", gz);
    }
    if let Err(e) = register_generated_asset(repo_root, name, &rel, prompt) {
        let _ = std::fs::remove_file(&out);
        return ui_error(&format!("500: {e}"), "500 Internal Server Error", gz);
    }
    // S89.3：同步部署到 web/（单文件复制）——新图立即 web_deployed=true，可预览/可换。
    let web_dst = repo_root.join("web").join(&rel);
    if let Some(parent) = web_dst.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let deployed = std::fs::copy(&out, &web_dst).is_ok();
    crate::routes::json200(
        &json!({
            "ok": true, "name": name, "path": rel, "size": size, "ratio": ratio,
            "bytes": std::fs::metadata(&out).map_or(0, |m| m.len()),
            "web_deployed": deployed,
            "note": "AI 生图：agnes_gen.py 落盘 + ui_manifest 保序登记 + web/ 部署",
        }),
        gz,
    )
}

/// S89.1：删除资产（引用中禁删）——扫描 3 处引用：
/// ① `asset_roles.json::roles` 中指向该 path 的 role；② `components_v1.json` /
/// `world_components.json` 中 `role` 等于该 role 的元素；③ `scenes.json` 的 `params.asset`。
/// 任一命中 = 400 拒删（用户拍板）；未引用 = 删 `assets/ui/<name>.png` + 从 `ui_manifest.assets` 移除（保序）。
#[must_use]
pub fn handle_asset_delete(repo_root: &Path, body: &[u8], gz: bool) -> Vec<u8> {
    let Ok(payload) = serde_json::from_slice::<Value>(body) else {
        return ui_error("400: body 非合法 JSON", "400 Bad Request", gz);
    };
    let Some(name) = payload.get("name").and_then(Value::as_str) else {
        return ui_error("400: 缺 name", "400 Bad Request", gz);
    };
    if !id_ok(name) {
        return ui_error("400: name 须 ^[a-z][a-z0-9_]*$（防路径穿越）", "400 Bad Request", gz);
    }
    let rel = format!("assets/ui/{name}.png");
    if !repo_root.join(&rel).is_file() {
        return ui_error("400: 资产文件不存在", "400 Bad Request", gz);
    }
    // 引用检查：哪个 role 指向该文件
    let roles_doc = read_json(repo_root, ROLES_REL).unwrap_or(Value::Null);
    let referencing_roles: Vec<String> = roles_doc
        .get("roles")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter(|(_, v)| v.as_str() == Some(rel.as_str()))
                .map(|(k, _)| k.clone())
                .collect()
        })
        .unwrap_or_default();
    for screl in [COMPONENTS_REL, WORLD_COMPONENTS_REL] {
        if let Ok(doc) = read_json(repo_root, screl) {
            for (scene_id, scene) in
                doc.get("scenes").and_then(Value::as_object).into_iter().flatten()
            {
                for element in scene.get("elements").and_then(Value::as_array).into_iter().flatten()
                {
                    if let Some(role) = element.get("role").and_then(Value::as_str) {
                        if referencing_roles.iter().any(|r| r == role) {
                            return ui_error(
                                &format!(
                                    "400: 资产被引用（{screl} {scene_id}.{role}），禁删；请先换图"
                                ),
                                "400 Bad Request",
                                gz,
                            );
                        }
                    }
                }
            }
        }
    }
    if let Ok(scenes) = read_json(repo_root, "assets/data/scenes.json") {
        let text = scenes.to_string();
        if text.contains(&rel) {
            return ui_error("400: 资产被 scenes.json 引用，禁删", "400 Bad Request", gz);
        }
    }
    // 未引用：删文件 + 从 ui_manifest.assets 移除（保序，保持原缩进）
    if std::fs::remove_file(repo_root.join(&rel)).is_err() {
        return ui_error("500: 删除文件失败", "500 Internal Server Error", gz);
    }
    let _ = std::fs::remove_file(repo_root.join("web").join(&rel)); // web/ 副本同步删
    if let Err(e) = mutate_manifest_asset(repo_root, "remove", &json!({"name": name})) {
        return ui_error(&format!("500: {e}"), "500 Internal Server Error", gz);
    }

    crate::routes::json200(
        &json!({
            "ok": true, "name": name, "path": rel,
            "note": "删除资产：文件 + ui_manifest 登记同步移除（引用检查通过）"
        }),
        gz,
    )
}

/// 上传登记的 `generated_at`（今日 `YYYY-MM-DD`，无 chrono 依赖：从系统时间取 date 部分）。
fn chrono_like_today() -> String {
    // 用 `date` 命令避免新依赖；失败回退空串（非关键字段）。
    std::process::Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

/// S88.1：换图写点——写 `asset_roles.json` 的 `role → path` 映射（UI 资料更新，业务逻辑零改动）。
/// 校验：① path 须在 `ui_manifest.assets` 登记（禁手写路径）② role 名合法 ③ 文件存在；
/// 写后跑 `ui_schema_check.py --check` 复验，FAIL 回滚（与 `apply_components` 同范式）。
/// 换图写点：写 `asset_roles.json` 的 `role → path` 映射。
///
/// # Errors
/// 读/写文件或门禁脚本异常时返回 `Err`。
pub fn apply_asset_roles(
    repo_root: &Path,
    roles_value: &Value,
    raw: &[u8],
) -> Result<Value, String> {
    let roles_obj = roles_value
        .get("roles")
        .and_then(Value::as_object)
        .ok_or_else(|| "asset_roles.json 缺 roles 对象".to_owned())?;
    // 资产池 = ui_manifest.assets[].file（单一事实源，禁手写路径）
    let manifest =
        read_json(repo_root, MANIFEST_REL).map_err(|e| format!("读 ui_manifest 失败：{e}"))?;
    let registered: std::collections::BTreeSet<String> = manifest
        .get("assets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| a.get("file").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let mut errors = Vec::new();
    for (role, path) in roles_obj {
        let Some(path) = path.as_str() else {
            errors.push(format!("role {role}: path 非字符串"));
            continue;
        };
        if !id_ok(role) {
            errors.push(format!("role {role}: 名字非法"));
        }
        if !registered.contains(path) {
            errors.push(format!("role {role}: path {path:?} 未在 ui_manifest 登记（禁手写路径）"));
        }
        if !repo_root.join(path).is_file() {
            errors.push(format!("role {role}: 文件 {path:?} 不存在"));
        }
    }
    if !errors.is_empty() {
        return Ok(
            json!({"ok": false, "errors": errors, "rolled_back": true, "note": "换图校验 FAIL，未写盘"}),
        );
    }
    let path = repo_root.join(ROLES_REL);
    let original = std::fs::read(&path).map_err(|e| format!("读 {ROLES_REL} 失败：{e}"))?;
    let before = FrozenSnapshot::take(repo_root);
    let normalized = canonicalize_indent2(raw)?;
    std::fs::write(&path, &normalized).map_err(|e| format!("写 {ROLES_REL} 失败：{e}"))?;
    let after_write = run_check_script(repo_root, SCHEMA_SCRIPT);
    if !after_write.ok {
        let _ = std::fs::write(&path, &original);
        return Ok(
            json!({"ok": false, "errors": [format!("写盘后 ui_schema_check.py FAIL：{}", after_write.summary)], "rolled_back": true, "note": "已还原原文件"}),
        );
    }
    let after = FrozenSnapshot::take(repo_root);
    let write_probe = before.write_probe(&after, &[ROLES_REL]);
    Ok(
        json!({"ok": true, "path": ROLES_REL, "bytes": normalized.len(), "write_probe": write_probe, "schema_check": {"ok": true, "exit_code": after_write.exit_code}, "note": "换图写点：role→path 映射 + ui_manifest 登记校验 + 写后门禁"}),
    )
}
