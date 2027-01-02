# 交接文档：把 rustyfiles fork 做成 Win11 Explorer 1:1（4K 屏笔记本接手版）

> 写给下一位接手的 AI。读完这份再读 `tools/dev-loop/LOOP.md`（循环协议全文）、`tools/dev-loop/loop_prompt.md`（无头 worker 的提示词）、`tools/dev-loop/DEVLOG.md` 末尾 200 行、`tools/dev-loop/TODO.md` 末尾。
> 前一台机器是 2880×1800（200% 推荐缩放）的 ASUS 笔记本；这一台是 **4K 屏 Win11 笔记本**，逻辑分辨率不同，**这正是让你接手的原因**。

---

## 1. 任务是什么、现在到哪一步

目标：把 `rustyfiles` fork（Rust + GPUI）做成与**本机原生 Win11 文件资源管理器 1:1**（UI 逐像素、按钮行为一致，唯一额外入口是「…」菜单里的 `rustyfiles 设置`），并且不慢于原生。顺序：**先 UI/逻辑到 1:1（视觉>99 且 逻辑>99）→ 再转入性能循环**；不结束 explorer.exe、不改 shell 注册表（真替换只在 VM 或用户明确同意时）。

仓库：`C:\Users\ASUS\win11-explorer-rs`（GitHub: `https://github.com/zergfff/rustyfiles_fork.git`，branch `main`，远端已推到 commit `3338379`）。上游只读参考 `gelenmedya/rustyfiles`。

截至交接（2027-01-02 16:45，旧机 2880×1800@200%）：
| 项目 | 结果 |
|---|---|
| 部署二进制 | `C:\Users\ASUS\AppData\Local\rustyfiles\current\rustyfiles.exe`（桌面快捷方式指向；编译产物 `target\fast\rustyfiles.exe`） |
| 逻辑 QA（88 项） | **99.6 / 100**（87 pass，1 partial：rename-conflict）——已过 99 |
| 视觉 4 场景 | 1300×820 **98.9** / 1024×640 **98.3** / 1600×1000 **99.1** / 亮色 1300×820 **98.8** |
| DPI 250% / 300%（旧机逻辑 1100×690 / 930×570） | **96.5 / 97.0** |
| 4K 逻辑尺寸预演（旧机 200% 下窗口 1280×672 / 1430×816） | **97.7 / 98.5** |
| 命令栏图标 | 已改用**原生 Windows 像素素材**，200% 下逐图标 0.0% 差（见 §4） |
| 菜单评分 | 工具刚建立（`menus.py`），首轮结果很差（宽度/行高/项目），**这是当前最大缺口**（见 §7） |

未完成：菜单 UI 对齐、1024 场景 98.3→99、DPI 250/300 残差、选中态启用色图标、之后才是性能循环。QA 最新文件：`shots/logic-r41.json`、`shots/sweep-scenarios-r41.json`。

---

## 2. 新机器（4K）上手清单

**git clone 里有什么、没有什么**：GitHub 上只有源码改动 + `crates/rf-app/assets/cmdbar/` + `crates/rf-app/src/cmdbar_icons.rs` + 本文件。**整套开发/评分/循环工具在 `tools/dev-loop/`（约 152 MB，含 541 个文件、大量对照截图、DEVLOG/TODO/LOOP/loop 状态），它在旧机的 `.git/info/exclude` 里、不在 GitHub**。接手前让用户把旧机 `C:\Users\ASUS\win11-explorer-rs\tools\dev-loop` 整个拷到新机同路径（或至少：所有 `*.py`、`*.ps1`、`*.md`、`*.json`、`shots/`）。
另需一并确认存在/按需重建：
1. `C:\Users\ASUS\AppData\Local\hermes\cache\scratch\rf-win11-dev\sample`（测试样本目录，9 项，**别污染**）：
   文件夹 `图片`、`项目资料`、`子文件夹 A`；文件 `demo.exe`、`notes.md`、`version.dll`、`说明.txt`、`文档.pdf`、`压缩包.zip`（内容任意，名字/类型保持；都可 2026-12-31 时间）。
2. `...\rf-win11-dev\config-score`（给评分的 rustyfiles 配置目录：开 explorer look、侧栏 pinned=10 等，与原生对齐用）。若丢失：首次用 `runcap` 或 app 里手动设置对齐原生（explorer look=开、详细资料窗格开、排序=名称升序、pinned 10 项），再保留该目录不再动。
3. 环境：Windows 11，Rust toolchain + VS Build Tools（旧机：rustc 1.100.1 / MSVC 14.44 / SDK 10.0.26100，crates 走 rsproxy，见 `.cargo/config.toml`）；Python 3.14 带 `numpy`、`pillow`；Hermes（`C:\Users\ASUS\AppData\Local\hermes\hermes-agent\.hermes\bin\hermes.exe`）；模型走 `opencode-go / deepseek-v4.1-flash`。
4. 显示缩放：设置 → 系统 → 显示 → 缩放，档位：100/125/150/175/200(推荐)/225/250/300%。4K 屏常见 250%/300%（逻辑 1536×864 / 1280×720），**先看这台机器默认缩放是多少**（`GetDpiForSystem`，新进程读）。
5. 部署目录约定：`%LOCALAPPDATA%\rustyfiles\current\rustyfiles.exe`（开发时也可直接测试 `target\fast\rustyfiles.exe`，但场景/截图都应有同一个 exe）。

---

## 3. 4K 专属重点（为什么换这台机器）

- 逻辑尺寸换算：物理 3840×2160 ÷ 缩放 = 逻辑。**4K@250% → 1536×864（工作区约 1536×816）；4K@300% → 1280×720（工作区约 1280×672）**。
- 旧机 2880×1800 在 250%/300% 只有 **1152×720 / 960×600** 逻辑，比 4K 窄——所以之前 250% 场景里“搜索框塌成只剩放大镜、详细信息按钮被挤出”这类问题只在**窄逻辑宽**下发生；到 4K 上它们**不复现**，但会出现新窗口尺寸组合（1536×816、1280×672 的**最大化窗口**）。这些之前只在旧机用 200% 下的大窗口近似测过（score 97.7 / 98.5）。
- 到新机第一轮就做：
  1. `python tools/dev-loop/scenarios_dpi.py --ours <exe>`（会把缩放切 250%、300% 再恢复 200%；**跑完确认恢复**）；看 `shots/sc-dpi250-stack-half.png`、`sc-dpi300-stack-half.png` 并用 `score.py --scale 2.5 --w <逻辑宽> --h <逻辑高>` 打分。**窗口逻辑尺寸常量可能写成旧机的 1100×690/930×570，见 `scenarios_dpi.py` 顶部 `SIZES` 逻辑，按新桌面改**（1536×816 可整窗，或保留 1100×690 也合法——两样都测：新最大化 + 与旧值可比）。
  2. 4K 最大化布局回归：`python tools/dev-loop/scenarios.py --ours <exe> --sizes 1536x816,1280x672 --no-light` 然后逐张 `score.py shots/sc-1536x816-nat.png shots/sc-1536x816-ours.png`（不加 --scale 默认 2.0/1300 基准的按图像缩放换算；`score.py` 支持 `--scale/--w/--h`）。
  3. 检查在 1536 宽（比旧机任何测试都宽）下的新问题：命令栏左右间距拉伸、详情窗格宽度（`((content-28)*0.37).clamp(180,480)` 逻辑）、列表列宽是否只固定 305/162/135/90、标题栏/标签条、窗口圆角等。
- 高 DPI 已知机制（都在代码里了，别弄坏）：图标取图按物理像素（`image_cache::ui_px(px)=ceil(px*scale)`；`shell_icon_ui`）；细节窗格大图 `shell_icon_ui(96)`；**250% 时详情行高特例 28.4 逻辑**（`folder_view.rs::row_h`，因为原生 71 物理px，非 70）；命令栏图标素材按 `ui_scale_percent()` 选 d200/d250/d300。**300% 时行高不用特例**（84 物理=28 逻辑，与 2x 一致）。
- 4K 屏 300% 下：`set_scale.ps1` 用 UIA 选「缩放」下拉框，Item 名带后缀如 `200% (推荐)`（脚本已处理）。`scenarios_dpi.py` 每个子进程都要 `SetThreadDpiAwarenessContext(PER_MONITOR_AWARE_V2)`（-4），DPI 读数必须**新进程** `GetDpiForSystem`（进程内会停留旧值）。

---

## 4. 命令栏图标素材（上次刚做完，别退回去）

- 素材：`crates/rf-app/assets/cmdbar/{d200,l200,d250,d300}/{new,cut,copy,paste,rename,share,delete,sort,view,details,caret}.png`，由 `tools/dev-loop/cmdbar_assets.py` 从原生窗口截图（`shots/sc-1300x820-nat.png`、`sc-light-nat.png`、`sc-dpi250-nat.png`、`sc-dpi300-nat.png`）按 16×16 逻辑格切图 + 去底 matte（合成回原底误差 ≤5/255）。
- 代码：`crates/rf-app/src/cmdbar_icons.rs`（`picture(icon, dark)` 用 `ui_scale_percent()` 选档：≥280→d300，≥235→d250，否则 d200；亮色一律 l200；`nudge(icon)` 是按钮内 ± 逻辑 px 位置校正）；`workspace.rs` 的 `toolbar_icon` 闭包（两处：`render_commandbar` 与 `render_bin_commandbar`）先走素材，失败再走旧矢量/glyph。
- 验证基准（200%）：每个图标格与原生 diff 0.0%、bbox 与蓝色像素数完全相等（new 52 / cut 140 / copy 136 / paste 122 / rename 161 / share 156 / sort 92 / details 170）。命令栏整条差异 1.46%（剩下是中文标签文字、分隔线、下拉小三角）。
- **注意坑**：素材取自“无选中”状态（cut 是暗蓝禁用色）。选中文件后的启用态颜色还没采。caret 素材一旦直接放 16px 会把「新建」按钮撑宽把整行右移 7px（已回退成原 10px 矢量）——要改下拉三角务必保持布局宽度不变。
- 重新生成素材：`python tools/dev-loop/cmdbar_assets.py`（依赖上面四张原生截图，换机重采后图片坐标可能不同，格子中心在脚本 `centers(W)`）。

---

## 5. 怎么评分（视觉 / 逻辑 / 菜单 / 性能）

### 视觉四场景（主分）
- 采图：`python tools/dev-loop/scenarios.py --ours <exe>` → `shots/sc-{1300x820,1024x640,1600x1000,light}-{ours,nat,stack,stack-half}.png`。脚本自己对齐原生状态（详细信息窗格 + 排序=名称升序、亮色切 `AppsUseLightTheme` 并在 finally 恢复）。`--sizes WxH,...` 可跑自定义窗口（如 4K 的 1280x672/1536x816），`--no-light` 跳过亮色。
- 打分：`python tools/dev-loop/score.py shots/sc-<name>-nat.png shots/sc-<name>-ours.png`（分区按图像逻辑尺寸等比换算，可加 `--scale/--w/--h`）。输出：8 个分区（titlebar/address/commandbar/sidebar/list/details/statusbar/bottom）的 `>12%` 像素差、mean、penalty，最后 `SCORE = 100 - gap`（gap=加权 penalty，单位≈百分点）。**目标：四场景都 >99**（旧机 1300/1600 已 99 附近；1024 是 98.3 最低）。
- 打分前注意：原生窗口必须处于标准状态（sample 目录 9 项、详情窗格开、名称升序、无选中）；重采会互相覆盖，先后打分。分数有 ±0.2 噪声。
- 视觉 QA sweep：每轮派子 agent 看 `stack-half` 图 + 全尺寸对照，产出 `shots/sweep-scenarios-r<N>.json`（条目：rank/status(ok/partial/fail/new/fixed)/region/diff/fix_hint，几十项），是下一轮修复清单。**sweep 必须包含：四场景 + dpi250/300 两张 + menus 六张 +（新机）4K 尺寸两张。**

### DPI 场景
`python tools/dev-loop/scenarios_dpi.py --ours <exe>` → 切 250%/300% 各采 ours/nat（`shots/sc-dpi250-*`、`sc-dpi300-*`、`stack-half`），还原 200%。打分见脚本内部（调用 `score.py --scale 2.5 --w 1100 --h 690`；新机按实际窗口逻辑尺寸改）。首次设置缩放可能弹 UAC/设置页 UIA，脚本会等 DPI 变到位。

### 菜单评分（新建、当前最大缺口）
`python tools/dev-loop/menus.py --ours <exe>`：原生/自研窗口同放逻辑 (40,40) 1300×820，分别点开 排序/查看/…/新建/空白右键/文件右键，`open−closed` 差自动框出菜单矩形，打印 `nat/ours bbox + d(w,h,x,y) + diff%`，保存 `shots/menus/{nat,ours,stack,stack-half}-<name>.png`。旧机首轮（200%）：
| 菜单 | 原生 逻辑宽×高 | 自研 | 备注 |
|---|---|---|---|
| sort | 155×239 @(367,142) | 宽 184 | 7 项内容、单选点、› 子菜单都有，但整体宽/行距/点/箭头大小不对 |
| view | 170×410 | 宽 233 | |
| more | 160×313 | 宽 298 | |
| new | 609×257 | 宽 489 | |
| ctx-blank | 237×350 | 226×249 | **少了约 100px 条目**（要补右键菜单项） |
| ctx-file | 242×350 | bbox 被整窗变化污染 | harness 待修（先看 `stack-ctx-file-half.png` 内容） |
`menus.py` 已知坑：`MENUS` 里 button 必须是 `"left"`/`"right"`（`ui.click` 只认这两个词）；点原生 XAML 菜单前必须真点一下标题栏空白"激活"窗口；每步后光标移到 (3,3) 再截图，避免 tooltip（"排序和分组选项。"）混进 diff；本机不要和 worker 同时跑。

### 逻辑 88 项
`tools/dev-loop/logic-rubric.json`（88 项，含权重/类别）；子 agent 逐项实测（UI 自动化点击/键盘/拖拽…）写 `shots/logic-r<N>.json`，然后 `python tools/dev-loop/logic-score.py shots/logic-r<N>.json` 出分（上限 100）。约束：“无 explorer 功能的一律精简掉”；唯一额外入口「…」里的 `rustyfiles 设置`；参考当前 99.6 的 `logic-r41.json` 复测。

### 性能（还没开始）
`tools/dev-loop/perf.py`（400 ms settle 窗、进程 CPU 增量、RAM 工作集；旧机基线：窗口出现 ~5×、首帧 2.5–4×、settled 3–3.4×、CPU 少 39–67%、内存少 36–44%）。转性能循环再做 PGO 等。

---

## 6. 循环怎么跑（保证不停）

**核心是 `tools/dev-loop/loop.py`**（看门狗）+ `loop-state.json` + `loop-lock.json` + `loop.log` + `loop_prompt.md`。
- Windows 计划任务 **`RustyFilesLoopWatchdog`** 每 10 分钟执行一次 `python tools/dev-loop/loop.py check`（本机注册命令示例：`schtasks /Create /TN RustyFilesLoopWatchdog /SC MINUTE /MO 10 /TR "python C:\...\tools\dev-loop\loop.py check"`；新机要有这一个任务，否则循环不会自启）。
- `check` 逻辑：paused/enabled=false → 跳过；有存活 worker（`loop-lock.json` pid 还在且 <12h）→ 跳过；`owner=desktop` 且 `heartbeat` <30 分钟 → 跳过（桌面 Hermes 会话在干活）；`now < next_due_at` → 跳过；否则 spawn：`hermes chat --query-file loop_prompt.md --oneshot --in <repo> --yolo --model deepseek-v4.1-flash --provider opencode-go --max-turns 160 --run-budget 10800`（后台 detached，写 lock，state 置 owner=headless/phase=worker_started，next_due=now+90min）。
- worker 每完成一个里程碑都更新 `loop-state.json`（owner/phase/heartbeat/next_due_at/note），并在 `DEVLOG.md` 追加 `## R<n>（日期 时间，sha）`、在 `TODO.md` 记待办。
- **桌面会话（你）和 headless worker 不能同时改代码/占桌面**：
  - 你动手前读 `loop-state.json`：若 owner=headless 且 lock pid 活着 → 你不要改代码、不要跑任何 UI 脚本（会互相抢窗口/切缩放/杀进程，把对方截图和评分搞乱），只向用户报告或等；
  - 你要长时间占用（编译+截图+QA）→ 把 state 写成 `owner:"desktop"`, `heartbeat:now`, `next_due_at:now+1800`，写完再干；结束时 `owner:"headless"`, `heartbeat:now`, `next_due_at:now` 交还（看门狗下一个 tick 会拉起 worker）。**每次桌面里程碑也更新 heartbeat**（<30 分钟窗口才有效）。
  - 停止循环：`python tools/dev-loop/loop.py pause`（或 state 里 paused=true）；恢复 `loop.py resume`；状态 `loop.py status`。
- 历史：旧机曾因模型供应商 `open-design` 402 余额耗尽把 worker 秒挂，已把 loop.py 里 `WORKER_MODEL/WORKER_PROVIDER` 固定成 `deepseek-v4.1-flash / opencode-go`，别改回默认模型。
- 进度汇报：旧机有 Hermes cron 任务 `1d6448fb0b33` 每 2 小时发进度（`cron/output/1d6448fb0b33/*.md`，走 inbox/消息平台）。新机可在 Hermes 里重建类似 cron（读 loop-state/DEVLOG 末尾，报告部署 sha、分数、预测完工时间）。
- **自己写监视脚本（三件套，建议新机第一件事）**：
  1. `loop_watch.ps1`（或 .py）每 5–10 分钟：读 `loop-state.json` 与 `loop-lock.json`；若 lock pid 不存在而 `now > heartbeat+15min` 且未 paused → 调 `python loop.py check`（幂等）；把异常写进 `loop-watch.log`；若 3 小时无 worker 且无 heartbeat 且未 paused → 发消息/桌面通知。
  2. 计划任务注册（两个）：`RustyFilesLoopWatchdog`（10 分钟 `loop.py check`）+ `RustyFilesLoopWatch`（你写的监视脚本，5 分钟，`-WindowStyle Hidden`，重启电脑后也要生效 `-LogonType S4U` 或 Interactive 均可测）。
  3. 验证：`schtasks /Query /TN RustyFilesLoopWatchdog /V /FO LIST`；手动 `python loop.py check` 看 `loop.log` 是否 `skip: ...`。
- 每轮循环节奏（旧机 ≈60 分钟）：worker 读最新 sweep+logic → 批量修 5–10 项 → 编译（2.5–3 分钟，用 `boost.py`：`python tools/dev-loop/boost.py cargo build --profile fast -p rf-app --bin rustyfiles`，boost 会把编译进程拉出 EcoQoS 用上 P 核）→ 杀 rustyfiles 测试实例防 os error 5 → 部署（备份 `current\rustyfiles.exe.<时间戳>.bak` 到同目录，再拷新 exe）→ 重采 4 场景/DPI/菜单 → 打分 → `delegate_task` 派两个 QA 子 agent（逻辑 88 项、视觉 sweep）→ 回来看结果继续。你去之前最好先看一眼 `tools/dev-loop/loop.log` 最后 100 行与 `loop-state.json.note`，确认 R42 进行到哪。

---

## 7. 待办（按优先级）

1. **菜单 UI 对齐**（P0，当前最大缺口）：用 `menus.py` 对每菜单逐项修——菜单外框宽度（sort 155 / view 170 / more 160 / new 609 逻辑px）、行高（原生 ~32，我们偏紧）、圆角、内边距、分隔线内缩、单选点大小（原生实心圆点比我们大）、子菜单右箭头（`ChevronRight` 要像原生小三角/›）、图标列宽；`ctx-blank` 补齐缺失条目（对照原生右键菜单截图逐项）；修 `menus.py` 对 ctx-file 的采集（整窗变化污染 bbox——可能因选中行/焦点变化，先 diff 前把光标归位/关 hover）。相关代码：`crates/rf-app/src/fluent_menu.rs`（大量 Metrics，`explorer_context` 开关）、`ctx_menu.rs`（`BarMenu::Sort/View/New/More`、`show_bar_menu`）。QA sweep 每轮要复核 6 张 `stack-half`。
2. **4K 实测**：如上 §3 的第 1、2 步；发现的问题进 sweep/修。
3. **DPI 250/300 残差**（旧机）：250% 下 commandbar 5.8% 主要剩标签文字/亚像素；列表行图标比原生小 1–2 逻辑px；300% 97.0 → 再提 0.5+。
4. **视觉 1024×640 98.3→99**：sweep 里已有细分项（先看 `sweep-scenarios-r41.json`）。
5. **命令栏图标**：选中文件后的"启用态"颜色未采（cut 暗蓝→亮蓝等）；caret 仍矢量。
6. **性能循环**（双 99 之后）：`perf.py` 基线→优化（PGO 等）→子 agent 评。
7. 杂项：`scenarios_dpi.py` 里的窗口逻辑尺寸写死 1100×690/930×570（按新机桌面改）；`scenarios.py` 默认三尺寸可加 4K 尺寸；`ctx_menu.rs` 里 `rustyfiles 设置` 命名/图标保持；i18n 只改 `t!()` key + `i18n_en.rs`。

---

## 8. 坑点清单（都踩过，别再踩）

- **不许**：`cargo fmt`；改 `locales/*.json`；改 git 历史/合成 SHA；结束 `explorer.exe` 或改 shell 注册表（只有 VM/用户同意）；`AGENTS.md`：一次一个改动、不加依赖。kill 进程只 kill `rustyfiles.exe`（12 个测试实例很常见；`target\fast\rustyfiles.exe` 被占用 → 编译报 os error 5，先杀再 build）。
- 构建：`python tools/dev-loop/boost.py cargo build --profile fast -p rf-app --bin rustyfiles`（direct cargo 会用 E 核）。全量 build ~2m50s，改一行重链也常 2–3 分钟；`cargo check --profile fast -p rf-app --bin rustyfiles` 快（20s）用于语法确认。
- 部署三步：杀所有 `rustyfiles` → 备份再拷 `target\fast\rustyfiles.exe` 到 `%LOCALAPPDATA%\rustyfiles\current\rustyfiles.exe`（PermissionError 重试）→ 启动部署版。部署后核对 sha256 一致。
- 截图：窗口本体用 GDI `PrintWindow(hwnd, mdc, 2)`（`runcap.print_window`/`scenarios.printwindow`）；**弹出菜单/右键菜单是独立顶层窗口**，必须用屏幕抓图 `PIL.ImageGrab.grab(bbox=窗口rect)`（且别的位置有窗口遮挡时要注意置前）；屏幕抓图前把鼠标挪到 (3,3)，否则 hover tooltip 进画面；`vision_analyze` 用 `deepseek-v4.1-flash`（opencode-go），慢且偶尔超时（长图先缩半再送）；视觉模型对细小文字/像素的判断偶尔会说反，**关键结论必须用像素统计（bbox/蓝像素/diff%）验证**，不能只信它说“看起来一样”。
- DPI 坑：`SetProcessDpiAwarenessContext(-4)` 必须在每个进程/线程生效；`GetDpiForSystem()` 在本进程里不会随缩放改变（要新进程读）；`SetWindowPos`/`SetCursorPos` 在 DPI-unaware 进程里会被虚拟化（250% 时窗口尺寸被缩成 2333×1469 之类的怪尺寸）；`scenarios_dpi.py` 里已处理（`SIZES` 与 `SetThreadDpiAwarenessContext`），别去掉。
- `set_scale.ps1`：Win11 设置缩放列表项名带后缀（`200% (推荐)`），脚本已用 `^[0-9]+%` + StartsWith 匹配；切完等 DPI；**每次跑完恢复 200%**（或新机默认档），否则后续截全错。
- 原生窗口状态：必须 详情窗格开（`ensure_details`，黄色文件夹图标探针是在右侧 22% 找黄像素）、排序=名称升序（`排序` 按钮 (442,112) → 菜单项 (480,173.5)；DPI 切换后原生会回落到文件夹存的排序，要重对齐）、无选中行；`SetForegroundWindow` 常静默失败，要先循环重试，仍不行就**点一下标题栏空白处**（capture_native 的做法）；点原生 XAML 按钮要 SendInput 式点击（`ui.click` 即可），`button` 只认 "left"/"right"。
- 多个同名 sample 窗口：`find_native()` 取标题含 sample 的任意一个；旧机曾因 worker 与桌面同时跑出多个 sample 窗口互相遮挡，截图全错——**动手前确认 loop-lock 不在**。
- 两路并发事故：旧机出现的“命令栏 0.93→3.35% 回归”其实是我这边用未完成的改动 build 了 target，被 worker 顺手拿去评测。别在 worker 活着时改 `target/fast`。
- 收费/模型：`open-design` 网关 402 已弃用；所有 Hermes 默认模型/provider 已切到 `opencode-go / deepseek-v4.1-flash`；`auxiliary.vision` 也须指向同一 provider（旧机 config）。若 worker 秒退出先看 `loop.log` 与 `hermes` 的 402/403。
- git push：旧机 git 是 Hermes 自带 git（`...\hermes\tools\git-2.56.1...`），系统配置里的 `credential.helper=helper-selector` 会弹 GUI 卡住；**push 要加** `git -C <repo> -c credential.helper= -c credential.helper=manager -c http.proxy=http://127.0.0.1:10808 -c https.proxy=http://127.0.0.1:10808 push origin main`（v2rayN 本地 http 代理 10808；没代理时直连 GitHub 常常超时）。**提交前别把 tools/dev-loop 加进去**（它被 `.git/info/exclude` 排除就是有意为之）。
- 评分口径：`config-score` 与开发配置隔离；子 agent 用全新临时 config 目录+单独启动；测试不许改 shell 注册表；亮/暗切换后记得恢复 `AppsUseLightTheme=0`；别污染 sample 目录（9 项固定）。
- `scenarios.py` 采 ours 时用 `runcap`（同样会关窗口）；`runcap --settle N` 可在高 DPI 多等一会再截（否则 hero 图标异步加载没出来会被误判“图标缺失”）。

---

## 9. 文件地图（`tools/dev-loop/`）

| 文件 | 作用 |
|---|---|
| `loop.py` / `loop_prompt.md` / `LOOP.md` | 看门狗与循环协议/worker 提示词 |
| `scenarios.py` | 4 场景采图+叠图（支持 `--sizes`、`--no-light`） |
| `scenarios_dpi.py` + `set_scale.ps1` | 250%/300% 缩放场景（UIA 切缩放、恢复 200%） |
| `menus.py` | 6 菜单对比评分（`shots/menus/`） |
| `score.py` | 分区像素评分（`--scale --w --h`） |
| `ui.py` / `runcap.py` | 逻辑坐标点击/右键/滚轮/按键、窗口自启动截屏 |
| `logic-rubric.json` / `logic-score.py` | 88 项逻辑清单与算分 |
| `cmdbar_assets.py` | 从原生截图切命令栏图标素材 |
| `boost.py` | 拉出 EcoQoS、用 P 核编译的 cargo 包装 |
| `perf.py` | 性能基线（400ms settle、CPU 增量、工作集） |
| `TODO.md` / `DEVLOG.md` | 待办与每轮证据（含每次部署 sha/size、分数、视觉/逻辑 QA 摘要） |
| `loop-state.json` / `loop-lock.json` / `loop.log` | 循环状态/锁/日志 |
| `shots/` | 全部对照截图与 QA JSON（`shots/menus/` 菜单、`shots/func/` 旧功能抓图） |

源码主要改动文件：`crates/rf-app/src/workspace.rs`（绝大部分 Explorer look 布局）、`folder_view.rs`、`fluent_menu.rs`、`ctx_menu.rs`、`image_cache.rs`、`icons.rs`、`theme.rs`、`i18n_en.rs`、`cmdbar_icons.rs`、`crates/rf-ui/src/{tokens,title_bar,scrollbar}.rs`、`crates/rf-win/src/{ctxmenu,window,desktop/registry}.rs`。`assets/cmdbar/` 在仓库里。

祝顺利——先看 `loop-state.json` 的 `note` 与 `loop.log` 最后 100 行，确认交接时 loop 停在哪个 R，再决定是你继续跑还是交还 worker。
