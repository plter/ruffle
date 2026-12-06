# 使用 Ruffle 内嵌 Flex 项目

本项目演示如何把一个 Flex（MXML）应用编译成 SWF，并以**内嵌资源**的方式交给 Ruffle 桌面端播放：SWF 在编译期被打包进 `ruffle_desktop` 可执行文件，运行时由内置的本地 HTTP 服务提供，无需外部文件。

> **注意**：官方的 Ruffle 仓库（`ruffle-rs/ruffle`）并不提供内嵌 SWF 的功能，请使用下面这个模板仓库的 `desktop-embed-swf` 分支。

## 获取项目模板

```bash
git clone https://github.com/plter/ruffle.git --branch desktop-embed-swf --depth 1
cd ruffle
```

说明：

- 仓库地址是 `https://github.com/plter/ruffle.git`，模板代码位于 `desktop-embed-swf` 分支；
- `--branch desktop-embed-swf` 会在克隆后直接检出该分支；
- `--depth 1` 只拉取最新一次提交，适合只想使用模板、不关心完整历史的场景；
- 该项目是在 Ruffle 基础上加入「内嵌 SWF」示例的衍生版本，并非官方发布。

后续所有命令都在克隆得到的 `ruffle` 目录中执行。

## 工作原理

```
src/Main.mxml
      │  asconfigc / mxmlc（Flex SDK）
      ▼
desktop/src/embed/movie.swf          （编译产物，已被 .gitignore 忽略）
      │  include_bytes! 编译期嵌入
      ▼
ruffle_desktop 可执行文件
      │  main() 启动内置 actix-web 服务（127.0.0.1:随机端口）
      │  opt.movie_url = http://127.0.0.1:<port>/movie.swf
      │  opt.no_gui = true
      ▼
Ruffle 播放窗口（显示 Flex 界面）
```

相关文件：

| 文件 | 作用 |
| --- | --- |
| `src/Main.mxml` | Flex 应用入口（`mx:Application`） |
| `asconfig.json` | asconfigc 编译配置：源目录 `src`、入口 `Main`、输出 `desktop/src/embed/movie.swf`、Halo 主题 |
| `desktop/src/embed/internal_server.rs` | 内嵌 HTTP 服务：`/` 返回 `Hello world!`，`/movie.swf` 返回 `include_bytes!("movie.swf")` |
| `desktop/src/main.rs` | 启动服务、把 `movie_url` 指向本地 SWF、关闭 Ruffle 自带 GUI |
| `package.json` | `dev` / `build` 快捷脚本 |

> `desktop/src/embed/movie.swf` 是构建产物，不纳入版本库。克隆项目后必须先编译 Flex 代码，否则 Rust 端因 `include_bytes!` 找不到文件而编译失败。

## 环境准备

1. **Node.js 与 npm**（用于安装并运行 `asconfigc`）。
2. **Flex SDK 4.6+**（Adobe Flash Builder 自带的 SDK 或 Apache Flex SDK 均可）。
   `asconfigc` 会依次检查 `ROYALE_HOME`、`FLEX_HOME` 和 `PATH`，也可以用 `--sdk <SDK目录>` 显式指定。
   当前开发机上使用的是 Flash Builder 4.6 的 SDK，例如：

   ```powershell
   # PowerShell
   $env:FLEX_HOME = "C:\Program Files (x86)\Adobe\Adobe Flash Builder 4.6\sdks\4.6.0"
   ```

   ```bat
   :: CMD
   set FLEX_HOME=C:\Program Files (x86)\Adobe\Adobe Flash Builder 4.6\sdks\4.6.0
   ```

   ```bash
   # bash / Git Bash
   export FLEX_HOME="/c/Program Files (x86)/Adobe/Adobe Flash Builder 4.6/sdks/4.6.0"
   ```

3. **Rust 工具链**（stable）与 Cargo；Windows 上需要 MSVC 构建工具（Visual Studio Build Tools）。
   首次编译 `ruffle_desktop` 依赖较多，耗时较长。
4. Windows 下默认使用 **DX12** 图形后端；若驱动不支持，可改用 `--graphics gl` 等参数（见下文）。

## 安装依赖

在项目根目录执行：

```bash
npm install
```

## 开发模式运行

```bash
npm run dev
```

该命令等价于：

```bash
npx asconfigc --debug=true
cargo run --package ruffle_desktop --profile dev
```

执行流程：

1. `asconfigc` 使用 Flex SDK 把 `src/Main.mxml` 编译为 debug 版 `desktop/src/embed/movie.swf`；
2. `cargo run` 编译并把 SWF 嵌入 `ruffle_desktop`，启动后自动打开 Ruffle 播放窗口；
3. 窗口中央显示 `Hello, World!`，控制台会输出 `trace("Hello, World!")` 的内容。

首次运行时 Cargo 需要下载并编译大量依赖，请耐心等待。

## 发布构建

```bash
npm run build
```

该命令等价于：

```bash
npx asconfigc --debug=false
cargo build --package ruffle_desktop --profile release
```

产物位于 `target/release/ruffle_desktop.exe`（Windows），SWF 已内嵌其中，可直接分发运行：

```bash
./target/release/ruffle_desktop.exe
```

## 修改 Flex 应用

直接编辑 `src/Main.mxml`，例如：

```xml
<?xml version="1.0" encoding="utf-8"?>
<mx:Application xmlns:fx="http://ns.adobe.com/mxml/2009"
                xmlns:mx="library://ns.adobe.com/flex/mx"
                width="100%" height="100%"
                layout="absolute"
                creationComplete="onCreationComplete()">

    <fx:Script>
        <![CDATA[
            private function onCreationComplete():void
            {
                trace("Hello, World!");
            }
        ]]>
    </fx:Script>

    <mx:Label id="greetingLabel" text="Hello, World!"
              horizontalCenter="0" verticalCenter="0"
              fontSize="36" color="#333333"/>
</mx:Application>
```

- 新增的 MXML / ActionScript 文件放在 `src/` 下即可（`asconfig.json` 的 `source-path` 是 `src`）。
- 修改后重新执行 `npm run dev`；`asconfigc` 会重新生成 SWF，Cargo 检测到 `movie.swf` 变化后会自动重新编译并链接。
- 若要换成自己的入口类或输出路径，修改 `asconfig.json` 中的 `mainClass` 和 `compilerOptions.output`。
- 图片、字体等资源建议用 Flex 的 `@Embed` 编译进 SWF（例如 `[Embed(source="logo.png")]`），这样无需额外配置服务器路由。

## 常见问题

**1. 编译报错：找不到 `desktop/src/embed/movie.swf`**

`include_bytes!` 在编译期读取该文件，请先编译 Flex 代码：

```bash
npx asconfigc --debug=true
```

或直接执行 `npm run dev`（会先编译 SWF）。

**2. `asconfigc` 找不到 Flex SDK**

设置 `FLEX_HOME` 环境变量，或显式指定 SDK 目录：

```bash
npx asconfigc --debug=true --sdk "C:\path\to\flex_sdk"
```

**3. 启动后窗口空白或图形后端崩溃**

Windows 下 `desktop/src/main.rs` 会默认把图形后端设为 DX12。可以通过 Ruffle 的参数临时覆盖：

```bash
cargo run --package ruffle_desktop --profile dev -- --graphics gl
```

可选值：`default`、`vulkan`、`metal`、`dx12`、`gl`。

> 注意：`npm run dev` 的脚本是 `asconfigc ... && cargo run ...`，通过 `npm run dev -- --graphics gl` 传参会被 Cargo 当作自身参数处理。需要传参时，请先编译 SWF，再直接运行上面的 `cargo run` 命令。

**4. 命令行传入的 SWF 路径没有生效**

这是预期行为：`desktop/src/main.rs` 在解析参数后强制覆盖了：

```rust
opt.movie_url = Some(Url::parse(&format!("http://127.0.0.1:{port}/movie.swf"))?);
opt.no_gui = true;
```

如需播放外部 SWF，请修改或移除这两行。

**5. 日志与 `trace` 输出**

默认日志级别为 `warn,ruffle=info,avm_trace=info`，因此 ActionScript 的 `trace()` 会显示在控制台。可通过 `RUST_LOG` 调整：

```bash
RUST_LOG=info,avm_trace=debug cargo run --package ruffle_desktop --profile dev
```

**6. Flex 功能不完整**

Ruffle 的 AVM2 实现仍在完善中，简单界面（如 `mx:Label`）通常没问题，但复杂的 Flex 组件、数据绑定或特效可能无法完整运行。遇到问题时可先用 ActionScript 3 最小示例定位。

## 扩展：让 SWF 访问更多资源

内嵌服务目前只提供 `/` 和 `/movie.swf` 两个路由（见 `desktop/src/embed/internal_server.rs`）。如果 SWF 需要运行时加载外部资源（XML、图片、其他 SWF），需要在该文件里增加路由，同时注意：

- 服务只绑定 `127.0.0.1`，不会暴露到局域网；
- SWF 中的相对 URL 会基于 `http://127.0.0.1:<port>/` 解析；
- 返回内容时设置正确的 `Content-Type`，SWF 资源可用 `application/x-shockwave-flash`；
- 资源同样可通过 `include_bytes!` 嵌入可执行文件，保持单文件分发。