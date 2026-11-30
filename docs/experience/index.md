# 经验库索引（Experience Index）

> 注：本文的「基线」记述属**历史**：像素基线机制已于 **S18.7b 退役**（三套 golden PNG + 三个 diff 测试均已删除）；
> 现行机制 = 结构不变式断言 + CPU↔Bevy 内存对拍。

**定位**：开发过程中踩过的坑与验证过的解法，唯一目的是让后续会话**不重复踩坑**。
本文件只放**规则 + 索引**；正文按主题分卷，见下方「分卷」。

## 维护规则（强制）

1. **触发即写**：同一问题第二次遇到还没写 = 违规；首次踩到新坑（工具/格式/平台/构建）必须当场新增条目。
2. **一条一坑**：`EXP-NNN` **全局递增、绝不重号**，写清「现象 → 根因 → 解法 → 验证」，不写空话。
3. **被推翻要改**：后续证据推翻某条结论 → 在原条目**头部加 `status:` 标记**（见下表 status 约定），正文保留「已作废/已解决」提示块，**不删条目**（保留错误路径本身就是信息）。
4. **落到正确的卷**：新增条目写入其主题分卷（格式/逆向/工具/构建/流程/代码），并在本表登记一行。
5. **关联**：任务 evidence 中引用条目 ID（如 `见 EXP-003`），台账 evidence 与本文件互相可追。
6. **与事实库的分工**：**事实库放"结论"**（`legacy/docs/facts/`，必须带证据），**本库放"过程与教训"**；结论必须先进事实库，再在本库记怎么拿到的。

### status 标记约定

| status | 含义 | 写法 |
|---|---|---|
| `active` | 当前有效（默认，可不写） | 省略 |
| `resolved by EXP-NNN` | 坑已解决，保留作经验 | `### EXP-NNN 标题（**status: resolved by EXP-NNN**）` |
| `superseded by EXP-NNN` | 条文已被作废，**不要照它行动** | `### EXP-NNN 标题（**status: superseded by EXP-NNN**）` |

> 约定（当前门禁未自动校验提示块）：`doccheck`（gate 第 9 项独立命令）校验 `EXP-NNN` 全库唯一 + 跨文档引用有效；status 标记格式与「被标记条目必须带提示块」为文档约定，当前门禁不自动校验。

## 分卷

| 卷 | 内容 | 条数 |
|---|---|---|
| [`formats.md`](formats.md) | 二进制/资源格式：容器、PCX、`.Map`、字体、音频、INI | 16 |
| [`reverse.md`](reverse.md) | **历史参照卷** 逆向方法论：exe 内部结构、语义交叉验证、结论推翻流程（非正向开发依据） | 4 |
  | [`tools.md`](tools.md) | 本机工具链与 MCP：IDA / Python / REA / clippy | 24 |
  | [`build.md`](build.md) | 构建与三端产物：工具链选型、wasm 壳、浏览器自动化 | 37 |
  | [`process.md`](process.md) | 流程与协作：验收纪律、并行会话、文档治理、oracle 规约、三方对账（EXP-058）、HD/键碰撞（EXP-060）、台账先行（EXP-063）、跨会话上下文注入（EXP-064）、台账回退防护（EXP-065）、开轮必读脚本化（EXP-070）、视觉回归基准图（EXP-072）、并行半成品归因（EXP-078）、机制≠规则（EXP-088）、固定种子 vs 新种子（EXP-089）、提交乱码文件恢复（EXP-092）、feature 门控 bin 门禁盲区（EXP-099）、required-features 双命中盲区（EXP-101）、交付壳换引擎的未覆盖产物盲区（EXP-107）、UI 视觉改动设计稿先行（EXP-114）、CCGS 借鉴分析「已替代」误判（EXP-186）、i18n 动态 key 拼接盲区（EXP-187）、双审计 A/B 协议（EXP-188）、doccheck2 项号文字漂移高频复现（EXP-189）、流程强化轮 3 面教训 git 还原/孤儿证据前缀/覆盖率分母（EXP-191）、数值声称点同组多文档口径漂移（EXP-192）、机器门禁自身结构失效盲区 wbs-checkbox-sync 加粗行解析（EXP-193）、gate 项号文字旧时点值全库残留（EXP-194）、gate 项号文字断言（S59.0 载体）+ WBS 表格形态对账（S59.1）三坑 + AUDIT R16/R17 处置 + 双盲对抗找游戏逻辑 bug/合理性（EXP-195）+ 易变平衡逻辑禁写进 rules 函数体（数据驱动，EXP-196） | 74 |
| EXP-195 | process | gate 项号文字断言（S59.0 载体）+ WBS 表格形态对账（S59.1）三坑：posmap 手工 JSON offset（`"short":` = 8 字符）值全解析成 `:` 恒 0 命中 / claimed 全行 contains 过宽 63 误报（改紧邻区 + 词边界防 doccheck 误吃 doccheck2）/ doccheck2 检查项号 ≠ gate 项号（历史条目时点豁免）/ S59.1 表格 pending 散字 3 误报（只认明确状态标注 + 历史文档豁免） |
| EXP-196 | process | 易变平衡逻辑禁写进 rules 函数体（数据驱动纪律）：双盲对抗 A-02/B-02 修 AI 决策公式时把战力比门控/金富余门控写进 `ai_policy_v2` 函数体（违背 economy.md「调平衡不改代码」）；修正 = 公式形态参数化进 `balance.territory.ai`（`siege_mode`/`upgrade_mode` 枚举 + `attack_threshold`/`upgrade_priority` 系数），代码只读数据选分支；门禁 = `check_code_standards.py` CS-5（rules 层非中性浮点字面量进系数乘法/比较门槛，棘轮基线） |
  | [`code.md`](code.md) | 代码级教训：文档与实现不一致、类型转换陷阱、UTF-8 编辑陷阱、门禁扫描边界、clippy pedantic、固化脚本契约、const 表 i18n、oracle 边界脚本、界错乱双 P0（EXP-059）、数值硬编码漏网（EXP-066）、触摸/渲染正逆成对（EXP-071）、渲染管线契约+越界求交（EXP-076）、忠实接线 Bank 注资（EXP-087）、快照基线编解码对称（EXP-093）、const 计数器自增整块渲染抛错（EXP-180） | 60 |

## 条目索引

| ID | 卷 | status | 标题 |
|---|---|---|---|
| EXP-001 | formats | | exe 里的资源名是 UTF-16 宽字符 |
| EXP-002 | formats | | pak 的 key 不是常见哈希，别再穷举 |
| EXP-003 | formats | | `LucencyPackage` 头部字段不是 4 字节对齐 |
| EXP-004 | formats | | 扫 `\x78\xda` 找 zlib 流会误报 |
| EXP-005 | reverse | | `.pdata` 别按 x86 布局硬解 |
| EXP-006 | tools | | 本机 Python 环境缺包、`pip` 不在 PATH |
| EXP-007 | process | | 低价值目标不要反复投入（`.rsrc` 解析两次失败） |
| EXP-008 | build | | 本机无 Docker → 放弃 macroquad docker APK 路线 |
| EXP-009 | process | | 二进制结构结论必须先 hexdump 再下笔 |
| EXP-010 | tools | | PowerShell 下 Python 报错噪声大 |
| EXP-011 | build | | 本机无 `rg`、`bash` 是 WSL 版，门禁必须用 PowerShell |
| EXP-012 | process | | 文档与环境冲突时，先改文档再开工 |
| EXP-013 | process | | 编译工具链后置（用户决策） |
| EXP-014 | tools | **resolved by EXP-031** | IDA 7.5 portable 的 Hex-Rays ARM 反编译器不可用 |
| EXP-015 | code | | clippy pedantic 反复触发的模式（workspace `-D warnings`） |
| EXP-016 | tools | **superseded by EXP-031** | IDA 7.5 portable headless 执行要点 |
| EXP-017 | formats | | `LucencyPackage` 三处事实推翻 + key 是「两类」 |
| EXP-018 | formats | | 重打包必须区分「可重导」与「原样复制」 |
| EXP-019 | formats | | 游戏自产 PCX 的头字段是「垃圾值」，靠强约束反解 |
| EXP-020 | formats | | `.Map` 宽高不能写成格式约束 |
| EXP-021 | formats | | 整数归一会静默变 0；WAV 实为 8bit |
| EXP-022 | process | | 三端差异只放后端，语义用「同一套断言」锁 |
| EXP-023 | formats | | INI 是 UTF-16LE 且必须保留原文才能往返 |
| EXP-024 | formats | | `GoldLand.Fnt` 位图的「12 像素」来自 bit 使用统计 |
| EXP-025 | formats | | ID 型 key 的绑定藏在容器自身的 `mapinfo.ini` |
| EXP-026 | formats | | 「头部字宽表」误读与 MSB-first 位序的几何判定 |
| EXP-027 | formats | | 地形「区域表」是整条 cell 流，`regions_off` 是尺寸不是偏移 |
| EXP-028 | build | | macroquad wasm 是「裸 wasm + gl.js」，不是 wasm-bindgen |
| EXP-029 | build | | headless Edge `--virtual-time-budget` 不驱动 rAF |
| EXP-030 | code | | `present_framebuffer` 文档说用 Viewport，实现却没接 |
| EXP-031 | tools | | IDA 9.4 正式版 Hex-Rays ARM 正常 → 解除 EXP-014 / 作废 EXP-016 |
| EXP-032 | tools | | 通用解析器别夹带特定布局校验 |
| EXP-033 | tools | | REA 6.0.0 ↔ OpenCode 互操作缺陷（两坑） |
| EXP-034 | process | | 并行会话工作树里先 git status 再动手 |
| EXP-035 | reverse | | 「事件 id 回填点」要同时搜写端与读端 |
| EXP-036 | tools | | REA supervisor profile 下「几乎所有工具」都撞 -32602 |
| EXP-037 | reverse | | `srand`/`rand` 是 coredll thunk → oracle 按 MSVC LCG 写 |
| EXP-038 | process | | 子代理声称 verified 后必须主线程独立复核 |
| EXP-039 | reverse | | `search_strings` 一次拿全资源/场景清单 |
| EXP-040 | process | | S3 模块 oracle 固定种子确定性公式约定 |
| EXP-041 | tools | | REA 定位维度错误 + 文档矛盾未读全 |
| EXP-042 | tools | | S3.12 会话 REA 冒烟再次失败（F-319 波动性第三例） |
| EXP-043 | code | | 双实现 + 差分对拍是冗余模式，公式/类型应单一源 |
| EXP-044 | code | | macroquad Texture2D 部分上传需 update_part，行级脏标记与之精确对应 |
| EXP-045 | build | | native macroquad 窗口下 `FramePresenter` 呈现失效 → 黑屏；且纹理 V 语义相反 → 画面翻转 |
| EXP-045（续） | build | **status: resolved** | native 端 S4.3 脏行带优化补做（`UploadMode::FullRebuild`，见 build.md） |
| EXP-046 | build | | 大依赖（opus-pure）feature 门控 + 单一路径：默认 wasm/native 不含 OGG 编码器 |
| EXP-047 | build | | 手工 `Mesh`+`draw_mesh` 弱引用纹理在 native macroquad 不渲染 → 黑屏；EXP-045 验证只查 stats 漏了像素输出 |
| EXP-048 | process | | 对抗审计发现的「可机械判定」检查项必须固化进 doccheck/gate，否则下一轮必然复发 |
 | EXP-062 | build | | macroquad `flip_y` 必须端侧固定（native 不翻 / wasm 翻），禁止因「画面反了」反复改（S5/S6 实测，Q053 重号修正：原误标 EXP-058，与 process 卷「子代理虚报」条撞号，另立 EXP-062） |
 | EXP-049 | formats | | 容器条目 key 的业务名由三级反查权威源提供，禁止裸哈希命名（S6.5 实测） |
 | EXP-050 | tools | | CJK 路径下 cargo `env!("CARGO_MANIFEST_DIR")` 损坏，bin 定位 repo 根优先 `current_dir()` |
| EXP-051 | code | | PowerShell `Set-Content` 重写会破坏 UTF-8 源码（CJK 乱码+换行合并），改源码禁用 PS 文本替换 |
| EXP-052 | code | | 门禁第 5/6 项扫全量 `.rs`，`src/` 内联 `#[cfg(test)]` 的 `expect`/`panic!` 同样被拦 → 单测放 `tests/` |
| EXP-053 | code | | clippy pedantic 拦 `f64 as u32` 与 `Copy` 按引用传；`#[allow]` 须挂 item 非 let |
| EXP-054 | code | | 固化脚本三契约（幂等/--report/非0退出码），且必须被门禁/循环消费才不算摆设 |
| EXP-055 | code | | `pub const` 表禁调非 const fn（E0015）；i18n 用「常量存 key + 运行时 sget 解析」 |
| EXP-056 | tools | | 多帧精灵 HD PNG 分帧命名（NN_hd_fK.png），Rust 侧须按帧列表注入（S7.5 实测；条目实体在 tools.md） |
| EXP-057 | code | | 门禁脚本判 oracle 须区分「类型重导出=允许」vs「oracle_* 函数调用=禁」（check_oracle_boundary，S8.8） |
| EXP-058 | process | | 子代理报「已 verified」必须 Test-Path + 实跑复核；台账 verified ↔ evidence ↔ 代码符号三方对账（S9.5 commands.rs 虚报教训，`check_ledger_reality` 第 14 项） |
| EXP-059 | process | | 地形 camera 钳位负值 + 触摸/渲染坐标系脱节 = 主地图界错乱双 P0（`terrain_camera` 去 `max(0)` 钳位，`grid_cell_at` 走等距投影逆变换，S10.1） |
| EXP-060 | process | | HD 资产不递归子目录 + 场景 key 碰撞 = HD 全失效 + 切场景残留（`read_dir` 非递归陷阱，注入数须断言=目录全量，S10.2） |
| EXP-061 | process | | 行内全路径引用（`ti_core::data::balance()`）vs use 声明——子代理风格漂移，改动前读既有 use 块，行内全路径=0（S10.3 教训） |
| EXP-063 | process | | doccheck 任务 ID 检查是散文全库扫描：新阶段任务先登记 `plan/ledger.yaml`（pending 即可）再写文档引用；散文范围写法「某阶段 x」会被当 token 抓，写「S10 系列」或逐个编号（S11 登记 S12 WBS 踩坑） |
| EXP-064 | process | | 子代理只拿到任务书 = 跨会话上下文丢失：会话起点 prompt 必注入仓库绝对路径 + crate 前缀 `ti-`（非 `ty-`）+ 关键符号路径 + 契约锚点 + 当前任务与已 verified 清单，回执逐条对齐否则返工（模块并行 loop 纪律） |
| EXP-065 | process | | 台账被文件级回退（`git checkout -- <file>`/restore 不进 reflog）会静默丢任务条目：23 条丢失 → gate 第 9 项 doccheck 115 error（旧 9 项体系时点值）；兜底 = gate 第 14 项「孤儿 evidence 检测」（旧时点值，现行 check_ledger_reality = 第 23 项）（`evidence/` 里任务 ID 命名的文件其 ID 必须在台账）+ 长阶段收尾即 commit |
| EXP-066 | code | | 表现层 `start_battle` 写死 `Unit{hp:1000,atk:150}` 与 `balance.combat.player{hp:2000,atk:60}` 漂移；属 P1-P5 白名单外，S10.5 审计留 unknown 不强制修，仅登记 + 写 evidence（check_hardcode/oracle_boundary 都抓不到，需双 agent 反向审计补洞） |
| EXP-067 | code | | 跨层几何公式（rules 逻辑坐标 ↔ 渲染投影）须正逆成对测试：逆变换(正变换(p))==p，单层公式自洽不算数（S10.5 审计发现，主地图触摸命中教训 EXP-059 的泛化） |
| EXP-068 | process | | 子代理开轮不读最新规范/EXP/契约 → 重复踩坑（ty-app 前缀、跨层几何不对齐、不知 gate 第 16 项查什么）：开轮必读清单 6 条 + 规范回执固化进 06_flywheel（飞轮单一事实源）+ 05 §4.5 + 03 §7 + doccheck2 第 8 项 `check_flywheel_readback` |
| EXP-070 | process | | 开轮必读靠 LLM 手动 Read 6 份文档 → 工具调用爆炸 + 漏读（P6 子代理漏读在途白名单）：`scripts/flywheel_readme.ps1` 一键生成完整必读（环境事实 + 6 文档 + 白名单 + 本域 EXP + gate 项 + doccheck2 断言），gate 第 17 项 `flywheel-readme -Check` 验证完整性，doccheck2 第 10 项 `check_flywheel_script` 固化 |
| EXP-071 | code | | 列表场景触摸命中带必须与渲染 `item_rect` 公式正逆成对：`touch.rs` 删旧常量/旧 API，新增 `scene_list_bands`/`slot_bands` 从 `ListLayout` 推导，三场景 `on_touch` 改读 `scenes.json`，doccheck2 第 11 项 `check_touch_render_pair` 固化（S11 审计 N3） |
| EXP-072 | process | | 表现层改触摸/渲染坐标后 `cargo test` 全绿却界面错乱（漏到用户截图才发现）：P4-1 只锁 PCX 解码基准，不锁「场景渲染最终像素」→ `visual_regression` 3 场景逐像素 diff + gate 第 18 项。正文见 `process.md` |
| EXP-073 | code | | 触摸/渲染 band 数必须 == 渲染行数，禁止硬编码：`select_role.rs` 硬编码 9 条带实渲 5 行，多出的 4 条静默选第 0 角色（EXP-059/071 第 3 次变体）→ band 数走场景常量 `ROLE_COUNT` + doccheck2 第 12 项。正文见 `code.md` |
| EXP-074 | process | | 数据表迁移必须对拍旧验收视觉：凭空重填 + `-item_h/2` 居中性误解 + 缺 key 静默置 0 + 视觉基准自生成（循环论证）→ `highlight_offset`/`gold_x`/`extra_scalar` + 基准=回归后旧视觉帧（EXP-059/067/071 第 4 次变体）。正文见 `code.md` |
| EXP-075 | process | | HD 精灵洋红框 = **两条路径各一根因**（RGB565 路漏 `idx==0` 跳过 + HD 路软 alpha/漏 blit），S13.5 只修 HD 路，而 native 默认走 RGB565 故"没解决"；**native 默认质量模式才是实机路径**。正文见 `process.md` |
| EXP-076 | code | | 「贴图覆盖菜单/错位」= 越界裁剪策略错 + 渲染管线无契约：Rust `ox.min(FB_W-1)` 把越界精灵拉回右缘，原版 `sub_5EAA8` 源窗求交为空即**整条不画**；z-order 本身无错 → `clip_rect` 纯函数越界早退 + 契约文档 + 快照门禁。正文见 `code.md` |
| EXP-077 | process | | 无原版渲染 ground truth 时禁止向用户索要截图（ARM WinCE exe 本机跑不起来；替代证据链=用户指认偏移量/像素对比工具/QEMU 系统模式需 WinCE 镜像；补网格层 a1[247]） |
| EXP-078 | process | | 并行半成品致 gate FAIL 时先归因再决定能否转 verified：git stash 基线对照法归因（stash 前后 FAIL 项集合 diff），本轮引入项修干净、并行半成品项不替别人修（evidence 写明归因），台账维持 in_progress，commit 只暂存本轮改的文件（显式列文件不用 -A） |
| EXP-079 | code | | UI 色彩统一 + 场景过渡动画 + 菜单交互反馈三件套：色彩常量单一文件源（chrome.rs）、TransitionState 淡入淡出、menu_item pressed 凹陷 + 选中正弦微光；帧动画用 AtomicU32（static mut 在 Rust 2024 编译错） |
| EXP-080 | code | | 帧级动画破坏像素快照确定性（render_snapshot_forward diff 1758）：快照入口 render_to_framebuf 归零 transition + reset_animation_state，实机路径保留动画（分治）；基线由修复后代码重生成（删三套 baseline 目录首跑落盘） |
| EXP-081 | code | | 真交叉淡化必须守卫「上一帧不存在」+ 防重入：首帧前 rendered_once=false 直接跳过过渡（否则 prev 是空白缓冲 → 全帧黑，render_parity 墨点率 0）；过渡中再 enter 沿用原 prev 只重置 t，不重抓半混合帧 |
| EXP-082 | code | | 「≥4 行序列在 ≥3 处重复」= 提取信号：chrome::scene_shell/scene_hint 收敛 6 场景样板，顺带把 hint_row 的 i18n::sget 双查（为算宽度）收成单查，省每帧查表 + String 分配 |
| EXP-083 | code | | EXP-051 复发：删 3 处未用 `use` 时用 PowerShell `Get-Content\|Set-Content` 批量改含中文注释的 .rs → 3 文件 CJK 乱码 + 注释与代码行粘连（fmt 报 unexpected closing delimiter）。含非 ASCII 的文件一律用编辑工具，改完立刻 fmt --check |
| EXP-084 | code | | TTF 软件光栅化（ab_glyph）：`TtfFont::from_bytes` 加载 + `rasterize` 逐字形 1px 描边 + `advance` 字宽；`MenuShell.ttf_font` 可选字段（None 时回退 5×7 位图）；`find_ttf_font` 搜 `assets/fonts/` 再 fallback 系统字体；LXGW WenKai GB Lite（SIL OFL）放 `assets/fonts/lxgw-wenkai-reg.ttf` |
| EXP-085 | code | | 数值平滑动画：显示值与实际值分离（`displayed_player_hp` / `displayed_boss_hp`），`approach()` 25% 步进 + 最小 1 确定性插值；`title_bar(animate)` logo 用 `glow_factor()` 闪烁；trait 扩展同步 mock（`render_intent.rs` VsHost 补 `pixel_at` / `displayed_*`）；`i32 as f32` 用 `#[allow]`，`usize as i32` 用 `usize::try_from` |
| EXP-086 | code | | EXP-051/083 复发（第 3 次）：PowerShell `Get-Content\|Set-Content` 改含中文 .rs → 整文件双重编码乱码（GBK/UTF-8）；新变体：捕获 native `cargo` 中文 stdout 前未设 `[Console]::OutputEncoding=UTF8` 也乱码 log；解法=源改一律 edit/write 工具 + 设 OutputEncoding + 用 Read 核对 |
| EXP-087 | code | | 忠实接线 `BuildManager` 须用宿主当前金注资：`Bank::new(0)` 让所有建造走「金不足被拒=状态不变」静默路径 → 建造加成恒 0（hp/atk +0,+0），拒绝时不报错难察觉；须核对加成真进战斗（seed=7 实测 hp=2040=2000+50−10） |
| EXP-088 | process | | 机制≠规则：`unlocked_maps` 有存档字段/UI 置灰但无「击败 BOSS→解锁下一图」推进规则（开档 `game_app.rs:535` 全解锁、全库无写入增长端）；定稿跨图前先查规则是否存在 → `progression.md` 定稿 + `rules/progression.rs` + `cross_map_demo`，app 层接线归渲染线 |
| EXP-089 | process | | 「跑多少次都一样」是固定种子回归测试的**正确**行为；要展示「每次都不同」用新种子 demo（无参=SystemTime 种子、`--seed N` 复现）；「随机/非固定」用选择指纹 distinct（366/400）+ 受控变异证明；数值断言须实测（m01=10 步不是 20） |
| EXP-090 | code | | clippy pedantic 值语义状态 + `single_match_else`（EXP-053 复发）：小 Copy 状态结构用值语义 + 功能式（`on_boss_defeated(mut self)->Self`）；`Some/None` match → `if let/else`；demo 参数 >7 挂 `#[allow(clippy::too_many_arguments)]` |
| EXP-091 | tools | | 文档文件含非法 UTF-8 坏字节时 doccheck `read_to_string` 静默跳过整文件 → 该文件全部检查行（如台账计数漂移）永久失声：release.md 实测 292 处坏字节（三字节字符第 3 字节被替 `0x3F`），计数行长期漂移未被 gate 抓到；解法=编辑前先扫坏字节确认文件是否「对 doccheck 可见」、只动 ASCII 区用字节级替换（EXP-051/083/086 教训）、全量修复另立任务。正文见 `tools.md` |
| EXP-092 | process | | 已提交的乱码（UTF-8→GBK 误读）文件恢复 = 找最后干净 commit + 拼接干净新段，**绝不**逆向「解码回去」：`git show <sha>:<path>` 逐 commit 找最后干净 blob（标题字节判干净）+ 工作树截取乱码后追加的干净新段 + `WriteAllBytes` 写回（勿 `Set-Content`）。正文见 `process.md` |
| EXP-093 | code | | 快照基线编解码不对称致「像素漂移」假阳（EXP-080 第 2 类根因）：渲染本身跨进程确定（3 次重生成哈希一致），漂移来自 PNG encode（`Rgb` 3 通道）与 decode（`EXPAND`+手工 `px*4` buffer+`next_frame`）通道/buffer 错位 → 解码行内右移 1 字节 → 87% 假阳 diff。解法：编解码对称无损（存 `Rgba`，按 `OutputInfo` 通道数归一）+ 上线前小 fixture 往返探针先证 0 mismatch。正文见 `code.md` |
| EXP-094 | code | | 渲染框架提取时像素面必须能被测试宿主拦截：框架认具体帧缓冲型→两型同名不同型编不过；绕过宿主 `RenderHost::fill_rect` 直接画具体缓冲→测试宿主记录不到（编译绿≠行为等价，`key_rects_have_pixels` 血条宽 0）。解法：`PixelSink` trait 解帧缓冲 + `HostCanvas` 桥把像素转回宿主 trait（只读几何才走 `shell()`）+ 闭包式 `with_canvas` 避 E0515。正文见 `code.md` |
| EXP-095 | code | | 居中 `cx - w/2` 与口径 `(W-w)/2` 在**奇数宽**时差 1px：hint 条宽断言数出 0 并连带打挂 3 套快照（看着像大改版）。解法：实现统一到「先减后除」`(2*screen_cx - w)/2`；奇数宽来自 TTF 文本 advance 非常量，别改测试口径也别重生基线。正文见 `code.md` |
| EXP-099 | process | | `required-features` 门控的 bin（element-dump / sprite-step / render-png / treasure-native / treasure-headless）不被 gate 第 1~3 项编译/lint ⇒ 官方排障工具静默失效（element-dump 长期编不过而 gate 全绿）。解法 = 新增 gate 第 4b 项 `clippy --all-targets --features ti-app/native-shell,ti-app/headless`，门禁计数 21→22。正文见 `process.md` |
| EXP-100 | process | | 脚本化批量改 import 的正则陷阱：捕获组 `+` 漏单段模块、前缀带尾 `::` + `split('::')[-1]` 得空串把限定名削成裸类型名（43 处全编译失败）；正解 `(?:…::)*`、插入点锚文件顶部 import 区、嵌套 mod 补 `use super::`、逐文件 `cargo check` + 全量 clippy 双跑当裁判。正文见 `process.md` |
| EXP-101 | process | | `required-features` bin 只在「目标+feature 双命中」时被编译：裸 wasm target build 跳过 treasure-wasm（需 `wasm-shell`），gate 的 clippy 组合又只覆盖 native 侧 feature → 借用错误 + wasm 独有 clippy 3 处旧伤漏网到 `build_wasm.ps1` 才爆；gate 第 4 项 wasm 分支并入 `clippy --features wasm-shell --all-targets` 复合判定。正文见 `process.md` |
| EXP-107 | process | | 交付壳换引擎时「未被任何门禁行编译的产物」会静默烂掉：android 壳因门禁 android 行不开 `android-shell` feature 被 cargo 跳过（实际早已编译不过），Bevy 交付壳（独立 workspace）的 wasm 分支从未被 clippy 覆盖（首次纳入即暴露 5 处死代码/告警）；解法 = 门禁 wasm 项直接指向交付产物（build + `clippy -D warnings`）+ 死代码当场清理 + 台账符号期望随退役迁移。正文见 `process.md` |
| EXP-108 | process | | 门禁检查的「行识别条件」写错 → 恒不触发 = 一个不存在的门禁：doccheck2 分卷条数对账用 `.md](` 判行，而首列实为 `[`code.md`](code.md)`（中间有反引号）→ 该检查自落地起一次都没真正执行 → 分卷表条数漂移（code +5 / tools +1）与索引缺 6 行长期无人发现；解法 = 判据改 `](` + 解析失败即报错 + 补齐漂移 + **负测纪律**（新检查上线前故意破坏一次看是否报红）。正文见 `process.md` |
| EXP-109 | build | | PowerShell 5.1 对「无 BOM 的 UTF-8 .ps1」按 ANSI(GBK) 解析 → 中文提示里的字节被误判成引号 → 整文件 ParserError；仓库里唯二的 `playbook.ps1`（AGENTS 的一键命令入口）+ `smoke.ps1` 缺 BOM → **入口从未跑起来**而门禁不跑这两个脚本（无人发现）；解法 = 补 UTF-8 BOM + CRLF、改完先 ParseFile 语法自检再真跑一次。正文见 `build.md` |
| EXP-049 | formats | | 容器条目 key→业务名反查必须走三级权威源（mapinfo.ini > exe UTF-16 资源名 > EXTRAS 多键证实名），禁止纯哈希命名（S6.5 实测）。正文见 `formats.md` |
| EXP-050 | tools | | CJK 路径下 cargo `env!("CARGO_MANIFEST_DIR")` 拼出的路径丢中文 → `fs::read` 报 os error 2；改用 `PathBuf` 逐段拼 + 编译期 `include_str!` 定位仓库根。正文见 `tools.md` |
| EXP-062 | build | | macroquad `flip_y` 必须端侧固定（native 不翻 / wasm 翻），禁止因「画面反了」反复翻转（S5/S6 后续实测）。正文见 `build.md` |
| EXP-102 | code | | Bevy 手搓插件表（`MinimalPlugins` + 手动 `add_plugins`）→ 实体在但一个像素没画（黑屏也算过验收）；必须用官方 `DefaultPlugins`。正文见 `code.md` |
| EXP-103 | code | | Bevy z 层：可见性要负值、排序是升序（背景最负才在最底）；正数 z 在相机背后。正文见 `code.md` |
| EXP-104 | code | | 离屏截图的采样点标签诱人：把四角采样当成「整屏铺满」，连改 3 处本来正确的代码。正文见 `code.md` |
| EXP-105 | code | | 原语表 z 层卓埋 / 行高变了栏位没算 / JSON `text_key` 先验存在。正文见 `code.md` |
| EXP-106 | code | | 原语批次的调用位置 = 层序；背景层必须在运行时内容**之前**画。正文见 `code.md` |
| EXP-110 | formats | | PCX 精灵抠透明不能假设固定键色（原版 PCX = 亮绿键 + dither 混色，非品红）：键色集合 = 亮绿 + 品红 + 四角落采样；AGNES 生图品红底改角落均值 + 容差 70 抠。正文见 `formats.md` |
| EXP-111 | tools | | PowerShell 5.1 `Get-Content -Raw`+`Set-Content -Encoding utf8` 改含 CJK 的源码 = GBK 误解码 + **吞换行**（160 处「注释与代码同行」）+ 加 BOM ⇒ 代码结构被静默改写；禁任何 cmdlet 写仓库文件（用编辑工具或 `python encoding='utf-8', newline='\n'`），已写坏用 `git checkout` 回滚后重做。正文见 `tools.md` |
| EXP-112 | code | | 模块化开发要先定**模块边界 + 函数清单**再落码（机械按行号切会切在 doc 注释中间、会重复定义 ⇒ 返工两遍）；编译节奏要**批量编辑 → 一次编译 → 报错一次性收口**，禁「改一处编一次」的探针节奏（2181 行拆分实测编译 10 次）。正文见 `code.md` |
| EXP-113 | code | | 工具缺位会逼你把**同一脚本写多遍**（一次性脚本不是规范，工具缺位才是病）：本轮 ~40 个临时脚本里同类被重写 2~4 遍 ⇒ 提升 3 个长期工具（code_outline/board_measure/ui_shot_probe）+ 工具台账 `14_tooling_catalog.md`（含 4 条流水线组合）+ `doccheck2` 第 26 项自动对账。正文见 `code.md` |
| EXP-114 | process | | UI 视觉改动缺「设计稿确认」门禁 ⇒ 返工全堆在收口阶段（S20.2 先落码后出图）：变更面声明只门控「改哪一块」，不门控「视觉方向是否被用户认可」；解法 = A 纪律固化「设计稿先行」（出图 → 用户确认留痕 → 落码 → ui_preview 验收闭环，00_index.md §UI 视觉改动：设计稿先行 + AGENTS.md 硬规则 9）。正文见 `process.md` |
| EXP-115 | code | | 脚本纪律「读得到 ≠ 跑不掉」：规范只落文档层 ⇒ 仓库外临时脚本照样写、门禁照样全绿（EXP-113 复发）；解法 = 纪律**落成门禁项**（doccheck2 第 27 项 `check_tooling_contract`：落地位置 / 台账表格行 / 登记要素 / 只读模式+非 0 退出，存量走棘轮基线）+ 补齐工具缺口（`ui_asset_batch.py` + `assets/ui_batches/*.json` 规格，含抠图可行性预检）+ AGENTS 硬规则 10 + 台账 §1.4 工具契约 / §1.5 组合优先；负测 4/4 命中。正文见 `code.md` |
| EXP-116 | code | | o.scale 与 shell vp.scale() 互为倒数却直接赋值 ⇒ 实机 area=270×480（画布 1080×1920 只显示中央 1/4、4× 放大），拖大窗口内容反而变小；门禁只验离屏 shot（1080×1920 目标、scale=1.0 恒正确）⇒ 潜伏 6 阶段未被抓；修 o.scale=1/(vp.scale()×zoom)，判据改读渲染真值 o.area（画布恒完整 + px/unit 随窗口翻倍，旧实现必 FAIL 可证伪），口径卡写进 12_bevy_usage.md 单一事实源 正文见 `code.md` |
| EXP-117 | code | | input_system 的 MousePos = AccumulatedMouseMotion delta 累加（初值=窗口左上 0,0），位置 = 光标相对启动时位置的位移而非绝对位置；光标不在左上角启动时所有命中偏移 → 首页 6 徽章一个都点不动。修：改用 Window::cursor_position() 绝对位置（逻辑像素），delta 累加仅作光标移出窗口时的回落。与 EXP-116 同类（单位口径错：注释写物理像素但 Bevy delta 实为逻辑像素）。门禁只验离屏 shot ⇒ 点击路径从未实测。 正文见 `code.md` |
| EXP-118 | code | | theme token 名与 航海夜色板 实际色相漂移；选色前必须解 RGB565 写回注释，暖深棕用 brass_dark/panel_wood 勿用 wood/panel_warm 正文见 `code.md` |
| EXP-119 | build | | parley 无 complex-scripts 时回退东南亚 4 语言字典，CJK 词分词未命中逐帧打 No segmentation model；bevy features += complex_script_segmentation 正文见 `build.md` |
| EXP-120 | build | | src/bin 下 bin 文件同时作另一 bin 子模块时 --all-targets 爆 E0433/E0601；[package] autobins=false 关自动探测 正文见 `build.md` |
| EXP-121 | code | | 提示 bar 双画：盒心 r.x+r.w/2-tw/2 vs 屏心 (1080-tw)/2，奇数宽差 1px；同元素几何必须单一事实源 正文见 `code.md` |
| EXP-122 | code | | wood_panel 与 selected_border 共用 brass ⇒ 选中不可辨；外圈改 gold_warm + 4px，判据用指示色 region_color_count 正文见 `code.md` |
| EXP-123 | tools | | flywheel_readme 旧解析只数顶格 ^Report=12，doccheck2 全 Report 去重=28；改 gate 结构后须同跑所有同口径消费方 正文见 `tools.md` |
| EXP-124 | code | | 一次性脚本给 scenes.json 加字段误用 json.dump(indent=2) 整文件重写（原 indent=1）→ 5672 行 churn；纪律=读原对象→定点回注→json.dumps(indent=1) 写出，gate check_scenes_canonical 守规范形（§18） 正文见 `code.md` |
| EXP-125 | tools | | PowerShell 5.1 控制台 GBK 代码页，Python 打印 CJK/特殊符号 UnicodeEncodeError 崩栈；跑 CJK Python 先设 \utf-8=utf-8，或重定向 UTF-8 文件（同族：cmdlet 写盘带 BOM = EXP-051/091） 正文见 `tools.md` |
| EXP-126 | code | | main_map on_hit 消费键 4..=7，但 scenes.json 该场景 0 个 pick_key 原语 ⇒ 主地图四键全不可点（用户报「没有筛子，玩不了」）；doccheck2 touch-render-pair 只断言文件含 pick_key 字样，未对账场景级必需键。 正文见 `code.md` |
| EXP-127 | build | | --shot 模式 finish_shot 退出判据 = 任一像素 >8 即算非空；冷启动（首建/冷 OS 缓存）时 wgpu 管线与贴图未就绪，截到 clear 色 (43,44,47) 全幅帧也「非空」⇒ 静默写出全灰空证据（main_map 连续两次，热缓存后同命令自愈），排查时被误判为 layout 注入回归。 正文见 `build.md` |
| EXP-128 | build | | 子 workspace 并回根 workspace 触发两条隐藏依赖冲突：① bevy 子 crate 版本漂移（bevy_text 0.20.1 vs bevy_internal 0.20.0）⇒ 钉 `=0.20.0` + 迁移旧 lock；② `links=alsa` 互斥（bevy 可选依赖 bevy_audio 的 alsa-sys vs macroquad/audio 的 quad-alsa-sys，**解析图含未启用可选依赖**）⇒ android 壳去 macroquad/audio + 本地音频桩；另：产物路径/子 profile/脚本命令三处同步改。 正文见 `build.md` |
| EXP-129 | build | | 换机器（Windows→Linux）续工三条坑：① `core.autocrlf=true` + 无 `.gitattributes` ⇒ Linux `git clone` 会把 CRLF 文件归一化，触发 doccheck2 BOM/CRLF 门禁误报 ⇒ 整目录拷贝 或 Linux 设 `core.autocrlf=input` / 补 `.gitattributes`；② `--shot` 需 GPU 上下文，Linux 无显示器 = wgpu 无上下文 ⇒ `xvfb-run` + mesa（lavapipe）；③ PowerShell 脚本 Linux 用 `pwsh -File`（无 `-ExecutionPolicy` 概念），Windows 专属段（IDA/REA、`D:\`、`cmd /c`）跳过；另：`ti-engine` 并回根 workspace 后产物落**根** `target/`，不再是 `crates/ti-engine/target/`。 正文见 `build.md` |
| EXP-130 | build | | wasm 浏览器 e2e 三条坑：① 任何 `MessageReader<PointerHits>` 调试系统会**消费** `PointerHits` ⇒ 饿死 bevy `build_over_map` ⇒ `PointerClick` 永不发（诊断只挂事件侧观察者，不读中间消息）；② 快速 `mouse.click` 可能同帧丢 `PointerClick`（press/release 须分帧）；③ WebGL canvas 不能 2D `drawImage` 读像素（恒 0）⇒ e2e 采样走 `page.screenshot()` + PIL。 正文见 `build.md` |
| EXP-131 | build | | gate.ps1 Linux 化两条坑：① cargo 在 `~/.cargo/bin` 但不在 Linux 默认 PATH ⇒ gate 第 1 项 `cargo fmt` 直接 FAIL（Windows 靠 rustup 初始化从不暴露）⇒ 脚本头 PATH 自举 + `& $cargoCmd` 全替换；② `$env:PATH = "$cargoBin:$env:PATH"` 触发 pwsh **ParserError**（`$var:` 的 `:` 被解析成作用域前缀） ⇒ 字符串里变量+冒号必须 `${var}` 花括号定界；改完先 `[scriptblock]::Create` 纯解析自检。正文见 `build.md` |
| EXP-132 | build | | e2e 场景导航禁用 Back 循环（select_role 无 Back 分支 ⇒ main_map 退回后死锁）：定位一律走 Enter 幂等前进链（index→select_role→select_map 的 Confirm 已选态原地不推进） + 点击加一次重试；headless 场景导航原则 = 幂等前进 > 后退链（后退语义各场景不一致）。正文见 `build.md` |
| EXP-133 | build | | wasm32 无文件系统 ⇒ asset_present() 恒 false ⇒ v5 环/岛/骰全灭；L4 亮像素比被 chart_full 亮背景掩盖 ⇒ 漏网，补 L5「环资产实取」层 正文见 `build.md` |
| EXP-134 | build | | 确定性 VS + 双方必损 + 一人一把武器 + 事件效果双字段 + 商人上限；模块自包含 cfg 单测注值 正文见 `build.md` |
| EXP-135 | build | | 确定性 VS + 双方必损 + 一人一把武器 + 事件效果双字段 + 商人上限；模块自包含 cfg 单测注值 正文见 `build.md` |
| EXP-136 | build | | 数据段增量 serde default 回退 + 每图事件/商人不变量 I9 + 地图包字段传播链（map.json→manifest.map→board.json） 正文见 `build.md` |
| EXP-137 | build | | 驻军按领地计一次（两格不重复）+ 攻占败交双倍 + 守方兵力=驻军+建筑防御 + 多人同格只打前一个 正文见 `build.md` |
| EXP-138 | build | | v5 = v4 + 席位人手/武器 + 领地驻军；迁移补默认资源 + 空驻军；守恒=舰队+Σ驻军(按领地) 正文见 `build.md` |
| EXP-139 | build | | 攻占非 HP 回合制（一次性确定性）+ 落他人格二选一（Confirm/Back）+ 守方兵力同源 + 驻军显示 + 席位资源初始化 正文见 `build.md` |
| EXP-140 | build | | AI 攻占判定=兵力模型（force::resolve 预测）+ 攻占结算复用玩家同口径 assault + 驻军自定 1/3 + 胜负双 toast + 测试种子法 正文见 `build.md` |
| EXP-141 | process | | AI 概念稿迭看 11 轮未收敛：逐元素修补低效（用户「总体去设计」）+ 图生图 ref 缩 100px 角色仍漂移 + 格子语义未先对齐（浮海石柱 vs 平面棋盘格）；解法=意图清单先行整体出图 + ref ≥150px/JPEG + 单帧锚 正文见 `process.md` |
| EXP-142 | process | | 对抗子代理审计 12_main_map_v6_vs_v2_spec.md 抓出 8 类缺口（无方法论文/无尺寸/无资产/无格类分层/无判据/终稿自相矛盾）；解法=重写规范 + VS 按 R1~R10 重设计 + 引擎真实渲染为准 正文见 `process.md` |
| EXP-143 | process | | 迭看图/渲染图必须落 evidence/ui_concept/ 顶层 + ui_thumb.py 侧车；禁止子目录/新目录乱放 正文见 `process.md` |
| EXP-144 | build | | APK 重建踩坑：android-activity 不在根 workspace members ⇒ -p 找不到兜 registry 0.6.1；x86_64 CC 变量名连字符 export 非法；android_entry.rs 首行 //! 被 include! 非法（E0753）；单 crate >15min 正文见 `build.md` |
| EXP-145 | tools | | wasm-browser-e2e L5 v6_*=0 误判：v6 资产实际文件名 assets/ui/v6/<name>.png，basename 不带 v6_ 前缀；判据 startswith("v6_") 恒 0 ⇒ 改 v6 专属 basename 集合 正文见 `tools.md` |
| EXP-146 | build | | 真机/MuMu 装 arm64 APK 报「32 位系统」+ 闪退：APK 内 lib/aarch64 非 Android 标准 ABI（应 arm64-v8a）⇒ NO_MATCHING_ABIS；extractNativeLibs=false 要求 .so 16KB 对齐 + 转译需解压 ⇒ 改 true 正文见 `build.md` |
| EXP-147 | build | | 真机可跑但没地图/图/资源：AndroidAssetReader 把 AssetServer.load("assets/ui/...") 原样给 AAssetManager.open，但 AAssetManager 根=APK assets 段（zip assets/ui/...）⇒ open("assets/ui/...") 找 assets/assets/ui/...=NotFound（wasm fetch 相对页面根含 assets/ 正常）；修复=自定义 reader 剥 assets/ 前缀 正文见 `build.md` |
| EXP-148 | build | | 用户「安卓应用图标没有，应用名也没有」：manifest 无 android:icon + 无 res/mipmap ⇒ 系统默认图标；硬编码 label 经 aapt2 link 后 aapt dump badging 无 application-label（部分 launcher 读不到）；修复=helm 生成 5 密度 ic_launcher + @string/app_name + aapt2 compile --dir res → link res.zip + 组装复制 res/ 正文见 `build.md` |
| EXP-149 | code | | Q014/Q019/Q056 三处重复审计发现固化：①doccheck2 collect_data_key_values 收 name_key/text_key/dungeon_name_key（白名单，排除 hud_key）②check_lcg_hex 扩扫 tools.md + 捕十进制 *214013 ③wasm_browser_e2e L5 改模式专属标记（v6 6 项 ≥4 / v5 9 类 + island_home + card_panel）防共用 basename 污染 正文见 `code.md` |
| EXP-150 | process | | UI 元素去掉 = 删 scenes.json primitives 原语（覆盖层会被 z 更高原语反盖）；同步删 on_hit 死分支/open_build_panel/孤儿字符串键/测试断言 正文见 `process.md` |
| EXP-151 | process | | UI 元素去掉 = 删 scenes.json primitives 原语（覆盖层会被 z 更高原语反盖）；同步删 on_hit 死分支/open_build_panel/孤儿字符串键/测试断言 正文见 `process.md` |
| EXP-152 | process | | wasm 音频不能在 Startup 直接播（AudioContext.resume 需用户手势）；bevy_audio 无内置处理，unlock_bgm_system 等首次交互后 spawn 正文见 `process.md` |
| EXP-153 | build | | 版本单源 = Cargo.toml workspace.package；产物名带版本；wasm 版本化应拷 _bg.wasm（非 raw 副本）；check_version_consistency 三方对账 正文见 `build.md` |
| EXP-154 | tools | | /api/tests?run=<id> 白名单枚举 id + 逐参数 Command::new（禁 shell 拼接）+ 后台 spawn + 日志落 evidence/console/logs；程序白名单 cargo/python3/pwsh/powershell 正文见 `tools.md` |
| EXP-155 | code | | S34.0 飞轮 R1 四查漏：CS-3 参数单字符（draw_result_scene `t`）/ lose 帧 hero 与战报框重叠 160px / creatures 合成图 4 次全图 blit 重复×4 / 战报 15%+20% vs 实际损失；拆函数/改布局前四查清单（参数名/布局求交/资产 blit 方式/文案参数） 正文见 `code.md` |
| EXP-156 | code | | 新代码进已有超限文件触发 audit_code 文件规模 FAIL（vs_anim_proto.rs 953>900）；零豁免不补棘轮，拆新文件（vs_anim_proto_landscape.rs 215 行）+ 需导出 helper 改 pub(crate) 正文见 `code.md` |
| EXP-157 | code | | 横屏 landscape.extra 键 x/y/w/h 非 8 整除触发 doccheck2 scene-layout-fidelity FAIL（vs x=60/980 y=380）；写横屏布局时坐标一律 8 整除 + 对称屏心 960 正文见 `code.md` |
| EXP-158 | build | | gate wasm-browser-e2e L5 主地图资产未取到（疑似 asset_present wasm 恒 false）；单独重跑 python3 scripts/wasm_browser_e2e.py L1~L5 全 PASS = transient（serve/资产加载时序）；e2e FAIL 先重跑再归因 + serve 供最新 wasm 正文见 `build.md` |
| EXP-159 | build | | git push 连接超时（Failed to connect github.com port 443 after 135s/Internal Server Error）transient；sleep 15-25s 重试成功；push 失败先重试（间隔递增），不要改 remote/不要慌 正文见 `build.md` |
| EXP-160 | tools | | 文档注释标识符缺反引号触发 clippy doc_markdown（含 tests/*.rs 测试文件）；cargo build 不跑 clippy 漏到阶段末才抓；提交前跑 clippy --all-targets（含测试）+ 注释标识符加反引号 正文见 `tools.md` |
| EXP-161 | code | | S38 横屏适配只把 spawn_draw_list 的 Rect/Text 改用 to_world_dims，Image op 仍用竖屏 to_world → 横屏 --shot 所有图片原语（岛/舵轮/罗盘/格）错位竖屏坐标（黑边+内容偏右上）；改 Image op 同口径 to_world_dims 即修 正文见 `code.md` |
| EXP-162 | code | | S38 横屏方向感知人工逐点改（to_world→to_world_dims、letterbox 方向感知），已漏 3 处（Image op/letterbox_size/zoom 锚点+resizetest 断言）；固化 doccheck2 第 16 项 `landscape-no-portrait-hardcode`（函数级扫 spawn_draw_list/pick_layer 禁 to_world + letterbox_size 须含 LANDSCAPE_W_I32）防复发 正文见 `code.md` |
| EXP-163 | code | | wasm_browser_e2e.py 加 --viewport=WxH（横屏 1920×1080 视口 + 截图名带尺寸后缀 + L4 m01 点击坐标布局适配）实测：wasm 横屏 L1 实例化/L2 渲染（19% 非黑 + 资产 2xx）/L3 交互/L5 环资产 PASS；L4 场景切换点击横屏不达——亮度阈值导航（bright<40 判已在 select_map）是竖屏口径，横屏各场景亮度相近（≈19%）首轮即命中，未导航到 select_map 正文见 `code.md` |
| EXP-164 | code | | 用户报 wasm 无横屏：bevy 0.20 wasm 把 #game canvas 尺寸设为 WindowResolution(540,960)（初始 WIN_W×WIN_H 竖屏硬编码），覆盖页面 CSS 100vw×100vh ⇒ 浏览器视口无论横竖，canvas 恒 540×960 ⇒ is_landscape=false ⇒ 恒竖屏 letterbox（native --viewport=1920x1080 横屏正确但 wasm 从未横屏）。修复：run() wasm 分支用 window.innerWidth/Height×dpr 初始化 WindowResolution（实际视口）。固化 第 14 项 `wasm-viewport-init`（run 须含 inner_width/inner_height） 正文见 `code.md` |
| EXP-165 | code | | 用户「发现你用了游戏引擎，但很多还是硬编码，不是遵守游戏开发/引擎使用的最佳实践」→ 审计：数据驱动/引擎机制已达标（px 坐标字面量 0、DefaultPlugins、bevy_picking、方向感知），主要硬编码违背 = F-01 颜色字面量 ~24 处（ui.rs/treasure_bevy/vs_duel/scene_render/bevy_app）+ F-02 ui.rs 尺寸魔法数字 18 处（字体/圆角/内边/gap/宽高）。处置：集中 ui.rs::palette 具名常量（值不变零视觉变化，CS-1 单源），固化 doccheck2 第 15 项 engine-no-color-literal 正文见 `code.md` |
| EXP-166 | code | | 用户延伸要求完整迁移 palette→Theme。关键：现有 Theme 令牌（menu_bg=蓝/text_on_wood=粉/secondary=绿/brass_light=黄）与 palette 色（棕/金/奶油）语义不匹配，naive 值交换劣化视觉 → 加 16 个 ui_* 新令牌保视觉（RGB565 量化 <1.6%）；const 派生用自写 theme_color（with_alpha/u32::from 非 const）；doccheck2 S17.2 三方对账定界 black→font_size 起点 + 字段名允许数字；撞色登记 palette_aliases；尺寸保持 palette（Theme 字号 i32 非 bevy_ui px 语义） 正文见 `code.md` |
| EXP-167 | code | | 用户延伸审计动画/时序 + VS 原型数据。发现：烘焙位图颜色字面量（0x20/0x12/0x08/0xFF/0xE8/0xC0 绕过 palette）+ 动效时序魔法数字（上飘 120/锚点 60/0.55/ShakeOffset 14/160/delta unwrap_or(16) 重复）+ 时序常量分散（STRIKE_*/HIT_STOP/POPUP_MS 模块顶）+ 作废 HP 回合制原型残留（player_hp=2000/三动作/4 道具，业务已迁兵力模型 S34.6，无 live 调用）。处置：集中 palette::DUEL_* 常量（值不变零视觉变化），doccheck2 第 15 项 ③ 时序扫描防再犯；F-05 记录判定保留作骨架 正文见 `code.md` |
| EXP-168 | code | | S39 build_data_chrome 把 ImageNode/Text/BackgroundColor 放无 Node 子实体 ⇒ bevy_ui 按 Node 提取不绘制；修复=内容合并回 Node 实体 正文见 `code.md` |
| EXP-169 | code | | S39 when=selected 过滤读 item 而非 pick_index ⇒ item=-1 全滤掉；修复=item=pick_index + validate_data 机器兜底 正文见 `code.md` |
| EXP-170 | process | | P0-2「每格式 0 未知字节」的判据命令 `verify --zero-unknown` 从未存在（verify.rs 在 git 全历史中从未出现），门禁第 7 项用载体存在性守卫 ⇒ 永久 SKIP ⇒ 判据从未执行（项目 DoD 的 P0~P4 全 pass 中 P0-2 长期不可达，且计划里的判据未落台账任务）；S46.0 落地载体 = crates/ti-tools/src/bin/verify.rs（真实数据 33 文件 / 305 条目 / 0 失败 ⇒ 首次真实通过）+ 门禁改 `--bin verify --` + 4 条单测；复发防护 = 判据命令须可实跑（多 bin 必显式 `--bin`）+ 载体缺失应 FAIL 而非 SKIP + 判据须对应台账任务号 | 正文见 `process.md` |
| EXP-171 | process | | 判据命令写在文档里但形式不可实跑（多 bin crate 裸 -- 形式 / bin 拼错 / crate 张冠李戴 / 引用退役载体）⇒ 判据从未执行；check_dod_commands.py 门禁第 25 项逐条解析载体 + 首跑抓 9 处 + 4 真伤修复 正文见 `process.md` |
| EXP-172 | process | | doc_numbers --fix 自称回写 8 处门禁项数声称，实际漏 gate.ps1 英文横幅 (N items) + doccheck2.rs expected 硬编码（权威基准）⇒ 门禁仍红、人肉补刀；S46.2 补两声称点 + 负例护栏（改 33 ⇒ 回写 34） 正文见 `process.md` |
| EXP-173 | build | | 用户「构建有问题，也没有构建成功」5 根因：① 签名助手 `/tmp/opencode/apksigner/{apksig.jar,SignV2.class}` 仓库外临时资产，/tmp 清理后 `ClassNotFoundException: SignV2` ⇒ 构建死在签名步；② S34 开 bevy_audio→cpal→ndk-sys `#[link(name="aaudio")]` 链接 `-laudio`，但 build_apk.sh 用 `android21-clang`（NDK libaaudio 仅 API≥26）⇒ `unable to find library -laudio`；③ `/api/build?run=` 无并发守卫（build_apk.sh 临时改根 Cargo.toml，多击 spawn 互踩）；④ 前端 build-trigger 每次 loadBuild 追加 3 按钮无限累积；⑤ build_artifacts.py apk artifact 硬编码 `dist/TreasureIsl-arm64.apk`，实际产物 `TreasureIsl-<ver>-aarch64.apk` ⇒ 已构建仍报未构建。S46.3 修复：官方 apksigner CLI + keystore 缺失自举 + [0/5] 依赖前置 + API 21→26 + minSdk 26 + build.lock 单构建互斥 + 按钮清空/禁用 + glob 判定 正文见 `build.md` |
| EXP-175 | process | | 主题包 compose.json 菜单牌未带 params.pick_key（S39 菜单牌有 pick_key=1+pick_index）→ 换 UI 后横屏菜单不可点 正文见 `process.md` |
| EXP-174 | tools | | Python3 json.dump 误传 encoding=（Python2 风格）→ open('w') 先截断再 TypeError，ui_manifest.json 留空 353 条资产登记全丢 ⇒ git 恢复 + 重新登记 正文见 `tools.md` |
| EXP-177 | build | | 主题背景大图（2K PNG）出图 preload 慢，--shot timeout 60 不够、115 才够；全量 gate 900s 超时（wasm build 523s+test 346s） 正文见 `build.md` |
| EXP-178 | process | | 内容运营换 UI 改 scenes.json index.landscape 默认（主题构图）→ landscape_drawlist 测试断言旧 S39 构图 FAIL；改测试=破零 Rust ⇒ 主题包保留 + scenes.json 默认恢复 S39 正文见 `process.md` |
| EXP-176 | process | | 平台 UI 向导加 theme 步（写 scenes.json 构图）后，layout 步仍断言 0 scenes.json diff → 冲突；修复 theme 非空 layout 改规范形验证 正文见 `process.md` |
| EXP-179 | code | | web/index.html loadBuild 触发按钮 setTimeout 回调写顶层 const loaded.build=false ⇒ 浏览器报 Assignment to constant，整块被 catch 掉显 /api/build 不可用；改 setTimeout(loadBuild,3000)（showPage 判 loaded 门） 正文见 `code.md` |
| EXP-180 | code | | S49.7 平台测试页重做后「功能不见了」根因 = `renderTestSummary` 的 `const evOk = 0` 却 `evOk++` ⇒ TypeError: Assignment to constant variable ⇒ 整块渲染落 catch（分组/清单全空）；且 catch 块引用已删 DOM id （`ts-tree`）二次抛错掩盖真因。处置：计数器改 `let` + catch 只引用现存元素 + 判据改**全站冒烟**（13 页逐页渲染 + 测试页 30 条逐条展开收集 pageerror）。教训：「元素在但内容空」第一嫌疑 = 渲染函数抛错，非「UI 被删」；与 EXP-179 同类根因（const 绑定重赋值）。正文见 `code.md` |
| EXP-181 | build | | 用户报安卓横屏不是全屏：项目坐标系写死 1080×1920 竖屏（S38 方案 A 已解：LANDSCAPE+is_landscape+prims_for+7场景landscape段）+ MuMu 驱动缺 VK_KHR_swapchain_mutable_format（wgpu 30 硬检查 SURFACE_VIEW_FORMATS → Surface::configure 失败黑屏，GLES 也挂，模拟器限制非项目）；winit 0.30 Android Resized 链路完整（无需 wasm_viewport_resolution 等价物）；真机当前 APK（含 S49.4d+S38）应已铺满 正文见 `build.md` |
| EXP-182 | build | | MuMu GPU 栈结构性不兼容 sRGB surface（EXP-181）⇒ 起 redroid 容器当 Android 测试设备：f2fs 走不通（宿主内核 7.0 无 f2fs）改 ext4 loop；binder 必须挂 ext4 镜像进容器（bind-mount 宿主 binderfs 会 SIGABRT）；P5 脚本加横竖屏兼容 + dumpsys 30 行扫描 + 渲染链路健康前置（0fps 时 P5-2/P5-3 如实 SKIP）+ am start -W 死等坑 + logcat 刷爆 timeout 防护；平台 MINIMAL_ENV_KEYS 加 ANDROID_SERIAL 透传；gate P5 0 failure 正文见 `build.md` |
| EXP-183 | code | | P5 判据飞轮 r1 对抗审计抓 12 洞修 7：P5-2 md5 判据太松（未用 SCREENSHOT_CHANGE_MIN 阈值）+ tap 坐标超界（MuMu 900 宽 tap 1600 误判 PASS）；P5-1 只查 mFrame 不查 surface（0fps 设备假 PASS）；P5-4 重启误判挂起（同 pid vs 异 pid 降级）；判据分级 = P5-1 窗口驻留 / P5-4 生命周期 / P5-2/P5-3 渲染出帧依赖；纯 CPU 设备三重限制无法全过，需 arm64 真机 正文见 `code.md` |
| EXP-184 | tools | | 平台 Rust 侧用 serde_json::to_string_pretty 重写 assets/ui_manifest.json → indent 1→2 + BTreeMap 键序重排 = 每次地块生图 3681 行全文件 churn；解法=清单写入唯一路径 scripts/ui_assets.py register-plot（json.dumps(indent=2) 保序）→ 零 churn（已登记 0 diff / 新条目 +9 行）+ 契约测试（幂等 + 逐字节不变） 正文见 `tools.md` |
| EXP-185 | tools | | v5「岛型卡」→ v6 不规则地块演进中，tile_<isle>.png 按岛型共用一张 + 提示词无负向清单 → 地块图里画船（与玩家船棋子叠层撞车）；解法 = 资产按格（tile_<map_id>_<格号>.png）+ 提示词负向清单（no ship/flag/character/animal/text）+ 14_plot_tile_spec.md 单一事实源（收口 v5/v6 旧措辞）；全 10 类岛 m04 首格入仓 正文见 `tools.md` |
| EXP-186 | process | | S50.4 收口把 CCGS「5 步协作协议逐 agent 内嵌」判进「4 不借鉴」（理由「loop.md §4 + 硬规则 2 已替代」）；用户质疑后查全库：loop.md §4 = 卡死与回退、硬规则 2 = 验收才算完成（均事后），不覆盖 CCGS 五步协议的**事前**面（提问→方案→拍板→草稿→批准）；现有事前约束仅角色禁区（一刀切只读）+ 开轮必读（只管读什么）+ A 纪律（仅 UI 视觉）= 全库 0 命中「先问再写/给 2-4 方案/草稿先过目/批准才落地」。教训：对照分析判「不借鉴」前必须 grep 验证我方是否真有等价载体，不能凭印象归「已替代」——事前协作协议面 = 真缺口（S51.0 改形态借鉴）。正文见 `process.md` |
| EXP-187 | process | | 静态扫 sget 字面量判孤儿 i18n key 会误报：format!("glmapm{N}") 等动态拼接 + territory.md 预置的副本 guard/benefit 文案当前 0 引用但非孤儿，须 grep 动态拼接点 + 查业务规格再判删 正文见 `process.md` |
| EXP-188 | process | | CCGS 双审计协议：A 完成度（功能缺口）/ B 一致性（值漂移/口径过期）独立并行不读对方结论；表现层→规则层 import = 正确分层（红线 1 越界指反向 rules→渲染），c1 契约补 7 模块公共面合法化 正文见 `process.md` |
| EXP-189 | process | | doccheck2 项号/工具契约项号/gate 项名等「项号文字本身」漂移 = 高频复现模式（R12 一次 20+ 处）：gate_data.json 数组顺序是机读源，文档文字「第 N 项」是手工镜像，S53/S54/S55 加 3 项后未回写 ⇒ 现状区（28_engine/README/AGENTS/rules/tutorial）全过期；修毕靠 cross-doc-counts/gate-items 双断言 + 对抗审计人工复核兜底（本轮不新增断言：项号引用面 20+ 处且 gate_data.json 顺序本身机读可信，文字漂移面靠 R12 清零 + 后续 gate 项数变更走 doc_numbers --fix 扩「项号文字」回写面）。证据 = evidence/r12-audit.log + r12-audit-find/audit.md 正文见 `process.md` |
| EXP-190 | process | | 轨道 3 机制审计 24 条（M-01~M-24）：① 分卷条数门禁 check_experience_volume_counts 判据 .md]( 永不成立 = 自落地起从未生效（M-09 修判据 + 负例护栏）② 五步回执历轮 0/10 落盘 = 机制两张皮（06 号 §4 补落盘判据 M-05）③ 停机口径「连续 2 轮 0/0/0」成本倒挂 = 第 1 个 0 轮即通过 + 第 2 轮降级可选（M-24 拍板，judge.rs 阈值 2→1 + 文档面全同步）④ re-audit skill 文本 Windows 路径冻结面 = C:\金银岛 + Temp（M-19 修 /tmp/opencode）⑤ blocked 行 evidence 假路径 = loop.md 补 schema 条款 + check_ledger_reality 加 blocked 校验（M-01/M-22）⑥ exp_log --check 正常态恒 FAIL = 改 2~3 处命中 PASS（M-08）⑦ 项号文字漂移 = 15 号行 36 + S56.0 台账立项（M-13/M-23） 正文见 `process.md` |
| EXP-197 | process | | 删 Landing::Battle 死分支后 toast.battle_fmt 成 i18n 孤儿（可删）；但 combat.item.* 4 key 经 chrome.rs 常量被 vs_proto/vs_anim_v4 渲染活路径消费（vs_duel 原型保留 = F-05 动效骨架参考）⇒ 禁删。判定 = grep 代码消费点 + 查 F-ID 登记 正文见 `process.md` |
| EXP-198 | process | | 业务文档审计疑点先 grep 代码实测坐实，分 4 类处置：真漂移（改数值/口径）/ 笔误滞后（改文档措辞）/ 设计空洞（记现状 + 拍板）/ 死代码（删 + 登记残留面）；数值声称点（如见 BOSS 时金 1338）须实测 board_measure 回写，禁凭文档旧值 正文见 `process.md` |
| EXP-199 | process | | HP→兵力模型迁移（S34.6 D5）残留 card_state.hp 暂存 + battle_damage 字段 + toast.battle_fmt i18n + board.rs Landing::Battle 死分支，长期挂编译面；迁移类重构须系统摸排残留面（实现/数据/i18n/资产/测试/example/文档）逐层清，非逐点删 正文见 `process.md` |
| EXP-200 | process | | H1② 拍板卡牌改人手，app host.rs apply_card_effect 已改 seat_crew，但 rules/cards.rs apply_card 仍写 CardState.hp（HP 暂存死通道）⇒ 两条路径口径不一致（rules 层死代码残留）；飞轮 R18 FIND 抓出。修复 = CardState.hp→crew + apply_card Damage/Heal 写 state.crew + 测试 reference_diff_cards/exhaust_progression 同步 + doccheck2 第 52 项 card-crew-alignment 守门 正文见 `process.md` |
| EXP-201 | process | | 测试体系专项审计：FIND subagent 2 次 harness 故障（OpenAI delta missing id/name）⇒ 主线程手动 FIND 覆盖 12 面（更可控，同飞轮 R18）；抓 2 真漂移：23号 §0「105 个集成测试文件」实测 103（HP 删除 3 文件未回写）、「evidence 757 文件〔排除 console/〕」实测 560（757≈当时全量口径，括注矛盾）；Q003 覆盖粒度：4 个 reference_diff_* 只登记 1 条 ⇒ 补 3 条 manifest（28→31） 正文见 `process.md` |
| EXP-202 | process | | 测试体系专项审计 FIND subagent 28 条（主线程+AUDIT 独立复核 27 CONFIRMED/0 REJECTED/1 PARTIAL）；FIX 24 条 + doccheck2 第 53 项 manifest-gate-posmap 守门；剩 Q013/Q014/Q015 平台规范承诺未实现=需人裁决项 正文见 `process.md` |
| EXP-203 | process | | R20 12 CONFIRMED+AUDIT 补报 Q013-Q015 全修；python open/write 批量改 .rs 截断 2 文件（git checkout 恢复 + 改 edit 工具）；exhaust 战斗段 HP 字段 + saveload 顶层 hp 标退役（business 定案 + deprecated + 文件级 allow） 正文见 `process.md` |
| EXP-204 | process | | R23/R24 三轮审计抓同源门禁盲区：动态拼 key 静态扫失明 + 数据搬出 scenes.json 后 8pt 门禁失效 + 整文件 CJK 豁免遮蔽玩家可见文案 + 新增正向断言自身可静默空转；解法=先正向后豁免+反向对账/扫描面随数据迁移同步扩/断言抗空转(0命中必报错)/豁免收窄为行级诊断宏，每条负例护栏实跑 正文见 `process.md` |
| EXP-205 | tools | | doccheck2 第29项 tooling-contract 只做源码子串匹配（--json token 出现即过），注释里写也算支持；新增第54项 cli-json-contract 用精确注册模式（add_argument("--json"/sys.argv判定）+ 双负例。首版用 contains("--json") 宽松匹配，改坏成 --jsonx 仍命中子串不 FAIL，收紧为精确串后负例精准报错 正文见 `tools.md` |
| EXP-206 | tools | | ui_verify.py 首版注释说用 TI_SHOT_NAME=ui_verify_<scene> 独立命名，但 subprocess.run 没传 env ⇒ 引擎落 bevy_native_*，工具读 ui_verify_* ⇒ nonblack=0 假空帧。另 --shot 每次启动要预载 assets/ui 200MB+（软件渲染 ~3000 tick），单张 844x390 实测 3m28s，6 组×2 场景 900s 超时 ⇒ 默认矩阵缩为 desktop+phone_landscape 2 档，全 6 档显式 --devices=all 正文见 `tools.md` |
| EXP-207 | process | | 台账加 5 条任务（367→372）后，doc_numbers.py --fix 只回写 release.md 一处，报『声称点与实测一致 0 漂移』但 doccheck2 仍报 AGENTS.md 缺现状声称点 + 26号:14/155/163 过期值。根因 = doc_numbers 的时点/现状区豁免把 AGENTS.md、26号行跳过了，而 doccheck2::check_cross_doc_counts 硬要求这些现状串。解法 = 手工按 task_close 每一步的 verified 数回写 AGENTS.md + 26号 4 处；收口完成再全部对到 372/372 正文见 `process.md` |
| EXP-208 | process | | 测试假判据三型恒真式/手搓夹具/吞 panic 现场 + manifest 45/113 + 结论 grep 日志尾 400 行；根因把测试数量当质量；解法=五路并行 S74：真实不变式+结构化 result.json+规则矩阵+变异得分基线+执行分层；每路注入 bug 自证非空转 正文见 `process.md` |
| EXP-210 | process | | 总纲「不手写像素」只文档无断言，index 徽章 36 行手写坐标漂移无人知；回答用户时还当中性权衡写进文档=粉饰。修=doccheck2「重复结构禁手写坐标」断言 + index 参数化生成器 + 文档标违规 + 质疑现状先查规范/断言如实判 正文见 `process.md` |
| EXP-213 | process | | 真机验证反复出现假问题（资产缺失/确认卡死），根因=并行 agent 在 20min APK 编译期改源码：.so 是旧源码编的，指纹却是编译后新源码写的⇒复用判据误判一致。根治=build_apk.sh 编译前抓指纹、编译后比对，源码变了拒绝交付；真机验证须等并行收工+指纹一致 正文见 `process.md` |
| EXP-214 | process | | S87 把 vs 纳入世界层编辑器，前端/文档都改了但 preview.rs 白名单与 preview_shot.py SCENES 两处没落地 ⇒ 发 vs 即 400；教训=「文档登记接线责任」≠「代码已落地」，须机器断言三面对账；同轮新增代码触发 F-01 硬编码颜色 + audit_code 函数超长 140 行 正文见 `process.md` |
| EXP-215 | process | | 服务端 --shot 慢因 WGPU 选中 llvmpipe 软件渲染（device_type: Cpu），非代码 bug；治本=复用项目 wasm 双端，新增 wasm 注入接缝 + iframe 实时预览，用户 GPU 真渲染无冷启 正文见 `process.md` |
| EXP-216 | process | | S87.7 初版 iframe 做成可交互游戏实例（按键导航/点击菜单/动画漂移），被用户点破；勘误=PREVIEW_MODE 置位后 input/1080命中/bevy拾取三系统早退 + vs 动画定格，前端文案改"只读版面预览" 正文见 `process.md` |
| EXP-217 | code | | index.menu 从 side_right 改 anchored 后渲染无菜单：anchored 分支没设 flex_direction（默认 Row），6 行横向挤压塌缩；补 Column+Stretch+row_gap+padding 修复 正文见 `code.md` |
| EXP-218 | process | | ui_editor.html::layoutBox 与引擎 component_layout_node 两套独立实现，anchored/side/center/bottom 多处公式不同 ⇒ 拖动落点与真渲染错位；前端全分支对齐引擎公式，高度因 Auto 保留示意 正文见 `process.md` |
| EXP-219 | process | | enable_write 写面开关本只管 apply，但前端 envelope() 与后端 parse_ui_post 两处都把它套在只读 validate 上；按 action 区分读写职责收敛 正文见 `process.md` |
| EXP-220 | process | | 用户判断换图=UI 资料更新（业务逻辑零改动）；先写设计稿定 4 项单一事实源 + 用户拍板协议，再落写点/选择器/上传/预览，全程零修A出B 正文见 `process.md` |
| EXP-221 | process | | S89 删除/生图端点：引用中禁删；保序写入用 python 读原文件保键序缩进（修 Rust Value 字母序 churn）；生图同步部署 web/ 保证资产池可见 正文见 `process.md` |

## 条目格式（写新条时照抄）

```markdown
### EXP-NNN 标签（格式/逆向/工具/构建/流程/代码）
- 现象：
- 根因：
- 解法：
- 验证：
```
