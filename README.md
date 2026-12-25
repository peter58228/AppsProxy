# AppsProxy

AppsProxy 是一款面向 Windows 的按程序代理工具。它可以把不支持代理设置的软件流量转发到 SOCKS5、SOCKS4、HTTP、HTTPS 代理或链式代理，并提供远程 DNS、UDP、连接查看、代理健康检查和断网保护。

## 项目来源与独立说明

AppsProxy 源于 Petros Aposporis 创建的开源项目 **proxidize**。感谢原作者完成底层流量转发、规则引擎、Windows 集成和界面框架，并以 MIT 许可证开放源代码。

本项目已经作为独立软件继续开发，主要原因是原项目没有多国语言支持，而在 AI 工具快速普及的今天，中文 Windows 环境迫切需要一款易理解、易配置的按程序代理工具。

AppsProxy 不再依赖原仓库，也不会自动跟随原项目更新。内部包名、可执行文件、配置目录、日志、窗口标识、更新源和发布流程均属于 AppsProxy。后续功能、兼容性和发布节奏由 AppsProxy 独立维护。

## 当前改进

- Rules 支持拖拽实时排序，规则仍按从上到下的顺序匹配。
- Rule 和 Proxy 都提供明确的“启用”开关。
- Add Rule 提供字段说明，帮助理解程序、目标、端口和匹配顺序。
- 支持界面语言切换，默认使用简体中文，并保留英文。

## 问题报告与建议

欢迎用户通过 GitHub Issues：

- 报告软件错误和兼容性问题；
- 提出功能建议、界面改进和翻译修正；
- 补充可复现步骤、相关日志和使用环境，帮助定位问题。

提交日志或截图前，请移除代理地址、用户名及其他私人信息。

AppsProxy 当前不接受 Pull Request，仓库的 Pull Requests 功能已经关闭。项目代码由维护者统一评估、实现和发布；问题报告与建议仍然非常欢迎。

详细说明参见 [贡献与反馈指南](CONTRIBUTING.md)。

## 构建

需要 Windows 10/11 x64、Rust MSVC 工具链和 PowerShell：

```powershell
powershell -File scripts\get-windivert.ps1
cargo build --release -p appsproxy
```

生成的程序位于 `target\release\appsproxy.exe`。

配置文件：`%ProgramData%\AppsProxy\config.json`  
日志目录：`%ProgramData%\AppsProxy\logs`

## 许可证

AppsProxy 延续 MIT 许可证，详见 [LICENSE](LICENSE)。WinDivert 使用 LGPLv3 / GPLv2 双许可证，并在构建时以未修改形式打包。
