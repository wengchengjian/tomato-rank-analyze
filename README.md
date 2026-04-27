# 番茄小说榜单提取 Pro

基于 Tauri 2.0 + Vue 3 + Rust 构建的桌面应用，用于浏览番茄小说排行榜、查看书籍详情、下载章节内容，并通过 AI 生成小说套路总结并导出为 CSV。

## 功能特性

- **排行榜浏览** — 自动解析番茄小说排行榜分类（男频/女频阅读榜等），支持切换不同榜单
- **书籍详情** — 查看书籍简介、封面、章节列表，支持在线阅读免费章节
- **章节下载** — 并发下载选中章节，保存为纯文本文件，支持 Cookie 认证访问付费章节
- **AI 套路分析** — 接入 OpenAI 兼容 API（DeepSeek 等），自动分析小说开篇套路（核心卖点、金手指设计、开篇拆解、节奏钩子）
- **CSV 导出** — 将榜单书籍信息及 AI 总结导出为 UTF-8 BOM 编码的 CSV 文件
- **自定义提示词** — 用户可自定义 AI 分析的 System Prompt 和 User Prompt 模板
- **分批处理** — AI 分析按 3 本一批顺序处理，避免单批次上下文过长

## 技术栈

| 层级 | 技术 |
|------|------|
| 桌面框架 | Tauri 2.0 |
| 前端 | Vue 3 + TypeScript + Pinia + Tailwind CSS |
| 后端 | Rust + Tokio + Reqwest + Serde |
| AI 接口 | OpenAI 兼容 API（DeepSeek / OpenAI 等） |

## 项目结构

```
├── src/                        # Vue 前端
│   ├── components/
│   │   ├── BookDetailModal.vue # 书籍详情弹窗
│   │   ├── BookList.vue        # 书籍列表
│   │   ├── CookieModal.vue     # Cookie 配置弹窗
│   │   ├── DownloadPanel.vue   # 下载管理面板
│   │   ├── ExportModal.vue     # 导出配置弹窗（含提示词自定义）
│   │   ├── LeaderboardSidebar.vue # 排行榜侧边栏
│   │   ├── ReaderModal.vue     # 在线阅读弹窗
│   │   └── ToastNotification.vue
│   ├── stores/                 # Pinia 状态管理
│   │   ├── auth.ts             # 认证/Cookie
│   │   ├── book.ts             # 书籍数据
│   │   ├── download.ts         # 下载任务
│   │   └── leaderboard.ts      # 排行榜
│   ├── types/index.ts
│   ├── utils/cn.ts
│   ├── App.vue
│   └── main.ts
├── src-tauri/                  # Rust 后端
│   ├── src/
│   │   ├── lib.rs              # 模块入口
│   │   ├── main.rs             # 程序入口
│   │   ├── types.rs            # 数据类型定义
│   │   ├── commands.rs         # Tauri 命令（核心业务逻辑）
│   │   ├── api.rs              # HTTP 请求与页面解析
│   │   ├── a_bogus.rs          # A-Bogus 签名生成
│   │   └── pua.rs              # PUA 加密解密
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── build.rs
├── .env.example
├── package.json
├── vite.config.ts
└── tailwind.config.js
```

## 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) ≥ 18
- [Rust](https://www.rust-lang.org/tools/install) ≥ 1.70
- [Tauri 2.0 CLI](https://tauri.app/start/prerequisites/)

### 安装依赖

```bash
npm install
```

### 配置 AI API（可选）

复制环境变量模板并填入 API Key：

```bash
cp .env.example .env
```

编辑 `.env` 文件：

```env
OPENAI_API_KEY=sk-your-api-key-here
OPENAI_BASE_URL=https://api.deepseek.com
OPENAI_MODEL=deepseek-chat
```

> 不配置 API Key 仍可正常使用排行榜浏览和章节下载功能，仅 AI 套路分析不可用。

### 开发模式

```bash
npm run tauri dev
```

### 构建发布

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`，包含 NSIS 和 MSI 安装包。

## 使用说明

1. **浏览排行榜** — 启动后左侧自动加载排行榜分类，点击切换不同榜单
2. **查看书籍** — 点击书籍卡片查看详情和章节列表
3. **在线阅读** — 点击章节标题即可阅读，付费章节需先配置 Cookie
4. **下载章节** — 勾选章节后点击下载，选择保存路径
5. **配置 Cookie** — 点击右上角「配置 Cookie」按钮，粘贴浏览器中的 Cookie 以访问付费内容
6. **导出 CSV** — 点击「导出」按钮，设置分析数量和章节数，可自定义 AI 提示词，导出含套路总结的 CSV 文件

## Tauri 命令一览

| 命令 | 说明 |
|------|------|
| `fetch_leaderboards` | 获取排行榜分组列表 |
| `fetch_books` | 根据排行榜 ID 获取书籍列表 |
| `fetch_chapters` | 获取书籍章节列表 |
| `read_chapter` | 读取单章内容 |
| `download_book` | 并发下载整本书 |
| `export_csv` | 导出 CSV（含 AI 总结） |
| `check_deepseek_key` | 检测是否配置了 API Key |
| `open_file` | 用系统默认程序打开文件 |

## License

MIT
