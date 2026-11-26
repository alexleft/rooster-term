> **语言：** [English](SECURITY.md) | 简体中文

# 安全策略

Rooster Term 处理敏感凭据与远程连接，因此我们高度重视所有安全漏洞报告。

## 报告漏洞

请**勿**直接提交公开 Issue，请通过 GitHub 私有安全通告渠道提交：
[报告安全漏洞](https://github.com/alexleft/rooster-term/security/advisories/new)
（仓库 **Security** 标签页 → **Report a vulnerability**）。

请在报告中说明发现的问题、复现步骤、受影响的版本与操作系统平台。我们通常会在一周内回复；修复发布后将公开安全公告并致谢报告者（如您希望匿名，可提前告知）。

## 支持的版本

安全修复仅针对最新发布版本提供。提交前请尽量确认问题在最新版本中仍然存在。

## 适用范围

适用范围包括：`rooster-term` 桌面应用、`rooster-cli` 命令行工具以及本仓库中的所有 Crate，例如主机密钥校验、身份认证、系统钥匙串与加密保险库存储、内置 SSH Agent、端口/Agent/X11 转发以及各平台安装包。

对于上游依赖（如 `russh`、`sm4` 等）本身的漏洞，建议同时向上游项目报告并通知我们，以便及时升级修复版本。
