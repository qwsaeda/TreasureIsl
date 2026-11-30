# S89 — 平台资源管理（删除 + AI 生图添加）

## 1. 定位（用户 2026-11-30 拍板）

用户："资源池的图片可以在平台删除，也可以生图添加。"——换图链路已通，但资源管理只能选现成的，缺删除/新增。本轮补齐，全程不改游戏业务逻辑。

## 2. 单一事实源与协议（先定规范，避免修A出B）

| 职责 | 单一事实源 | 谁写 | 约束 |
|---|---|---|---|
| 资产登记（名字/文件/role/params） | `assets/ui_manifest.json::assets` | 生图端点 / 删除端点 | indent=2 保序；disk↔registry 双向同步（gate 守） |
| 磁盘图片 | `assets/ui/<name>.png` | 生图 / 删除 | 删除时同步删文件 + 登记 |
| 浏览器可加载集 | `web/assets/ui/<name>.png`（S35 引用集） | `build_wasm.ps1` | 生图后须重跑构建才能预览；资产池按 `web_deployed` 过滤（S88 UX 补修 3） |
| role→图映射 | `assets/data/ui_schema/asset_roles.json` | 换图写点（S88） | 删除前须确认无 role 引用 |
| AI 生图 | `scripts/agnes_gen.py`（Agnes Image 2.5 Flash） | 已有范式 `/api/gen-island|gen-plot` | key 来自 `.env`；缺 = 400 如实上报 |

## 3. 协议（用户拍板）

- **生图**：复用 `agnes_gen.py` + 现有 `handle_gen_asset` 范式。新增端点 `POST /api/asset/generate`
  body `{name, prompt, size?, ratio?, role?}`：name `[a-z][a-z0-9_]*`（防穿越）→ Agnes 生图 →
  `assets/ui/<name>.png` → **登记 `ui_manifest.assets`**（保序）→ 返回。可选图生图（ref URL）。
- **删除**：新增端点 `POST /api/asset/delete` body `{name}`：`name` 白名单 →
  **引用检查**：扫 `asset_roles.json::roles` + `components_v1.json/world_components.json`
  的 `role`/`asset` 字段，被引用 = 400 拒删（用户拍板"引用中禁删"）→
  未被引用 = 删 `assets/ui/<name>.png` + 从 `ui_manifest.assets` 移除（保序）→ 返回。
- 两端点均登记 `console_commands.json::api_endpoints` + `console_sources.json::write_whitelist`
  （`assets/ui/` + `assets/ui_manifest.json` 已是 S88 写点，无需新增）。
- 前端：资产池 tile 加「删」「生」操作；生图弹窗（提示词/尺寸/比例/name）；删除二次确认。

## 4. 验收判据

- 删除：未引用资产 → 文件+登记都删；被 role/组件引用 → 400 拒删且文件仍在。
- 生图：提示词 → 落盘 PNG + ui_manifest 登记；AGNES_API_KEY 缺失 → 400；name 非法 → 400。
- 删除/生图后 `ui_schema_check` / `validate_data` 0 error；gate 0 failure；三方对账。
- 不破坏 S35「未引用图 0 进包」标准（生图产物需 build_wasm 后才部署，资产池按 web_deployed 过滤）。

## 5. 任务（台账）

S89.0 立项+设计稿 → S89.1 删除端点（引用检查+保序登记）→ S89.2 生图端点（agnes+登记）→
S89.3 前端资产管理 UI → S89.4 门禁/收口推送。
