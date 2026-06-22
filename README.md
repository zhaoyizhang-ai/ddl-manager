# DDL Manager

一个轻量级的桌面 DDL（截止时间）管理工具，支持北大教学网一键导入。

## ✨ 功能

- **DDL 管理** — 创建、编辑、删除、标记完成
- **项目分类** — 按课程/项目分组管理
- **列表视图** — 带优先级、状态、倒计时
- **日历视图** — FullCalendar 月/周/日视图
- **教学网导入** — 一键从北大教学网导入作业 DDL
- **Notion 导出** — 同步到 Notion 数据库（开发中）
- **系统通知** — macOS 原生通知支持

## 🚀 快速开始

### 环境要求

- Node.js >= 18
- Rust >= 1.70

### 安装运行

```bash
# 克隆仓库
git clone https://github.com/zhaoyizhang-ai/ddl-manager.git
cd ddl-manager

# 安装依赖
npm install

# 开发模式
npm run tauri dev

# 构建应用
npm run tauri build
```

## 📖 使用说明

### 创建 DDL

1. 点击右上角「新建 DDL」
2. 输入标题和截止时间
3. 支持多种时间格式：
   - `23:59` — 今天 23:59
   - `24 17:50` — 本月24日 17:50
   - `12-23 17:50` — 今年12月23日
   - `2026-12-23 17:50` — 完整日期

### 教学网导入

1. 点击侧边栏「教学网导入」
2. 输入学号和密码
3. 选择导入到哪个项目
4. 点击「开始导入」

## 🛠️ 技术栈

- **前端** — Vue 3 + TypeScript + Vite
- **后端** — Rust + Tauri 2.0
- **数据库** — SQLite
- **日历** — FullCalendar

## 📁 项目结构

```
ddl-manager/
├── src/                          # Vue 前端
│   ├── components/               # UI 组件
│   ├── pages/                    # 页面视图
│   ├── composables/              # 逻辑复用
│   └── types/                    # TypeScript 类型
├── src-tauri/                    # Rust 后端
│   └── src/
│       ├── commands/             # Tauri 命令
│       └── db/                   # 数据库
└── package.json
```

## 📦 构建

```bash
# macOS
npm run tauri build

# 应用位置
src-tauri/target/release/bundle/macos/DDL Manager.app
src-tauri/target/release/bundle/dmg/DDL Manager_0.1.0_aarch64.dmg
```

## 📝 License

MIT
