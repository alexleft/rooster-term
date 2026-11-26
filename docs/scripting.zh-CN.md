> **语言：** [English](scripting.md) | 简体中文

# 脚本自动化

Rooster Term 支持运行轻量级脚本来自动驱动会话：例如分步登录设备、按顺序执行命令，或等待特定输出并做出响应。脚本使用 [Rhai](https://rhai.rs) 编写，语法风格接近 JavaScript 与 Rust。

## 运行脚本

脚本为保存在 **scripts 文件夹** 中的 `.rhai` 文件，位于配置文件同级目录：

| 系统 | Scripts 文件夹路径 |
|---|---|
| Linux | `~/.config/rooster-term/scripts/` |
| Windows | `%APPDATA%\rooster-term\scripts\` |
| macOS | `~/Library/Application Support/rooster-term/scripts/` |
| 便携模式 | `rooster-term.exe` 旁的 `scripts\` |

最便捷的打开方式是在标签页右键菜单（**Run script** 下）或命令面板（`Ctrl+Shift+P`）中选择 **Open scripts folder**。首次打开时会自动创建目录并生成一个 `example.rhai` 示例文件。

运行脚本的方式：

- 右键点击标签页 → **Run script** → 选择对应脚本；
- 打开命令面板并选择 **Run script: …**；
- 在已保存会话中设置 **Run on connect**，每次连接该会话时自动运行。

脚本运行期间，终端上方会显示正在运行的脚本名称及 **Stop** 停止按钮；脚本推送的通知与执行结果会显示在底部状态栏。

## 内置函数与环境变量

| 函数 | 说明 |
|---|---|
| `send(text)` | 向会话发送 `text`，效果等同于手动输入。 |
| `send_line(text)` | 发送 `text` 并附带回车换行。 |
| `wait_for(text)` | 等待输出中出现 `text`；匹配成功返回 `true`，超过 30 秒返回 `false`。 |
| `wait_for(text, seconds)` | 带自定义超时秒数的等待，如 `wait_for("$ ", 5)` 或 `wait_for("ok", 0.5)`。 |
| `sleep(seconds)` | 暂停指定秒数，如 `sleep(2)` 或 `sleep(0.25)`。 |
| `notify(message)` | 在底部状态栏显示 `message`。 |
| `ask(question)` | 弹窗提示用户输入文本并返回结果；取消则中止脚本。 |
| `ask_password(question)` | 同上，输入内容以密文掩码隐藏。 |

脚本中还可直接读取以下会话上下文常量：

| 变量 | 示例 |
|---|---|
| `SESSION_NAME` | `"web-1"` |
| `HOST` | `"web1.example.com"` |
| `USER` | `"deploy"` |

`wait_for` 会匹配自脚本启动或上一次 `wait_for` 匹配之后新收到的纯文本输出（已剥离 ANSI 颜色与控制序列），并消费至匹配位置为止，因此连续两次调用会等待提示符再次出现。

## 示例

在网络交换机上进入特权模式（通过弹窗输入密码而无需落盘保存）：

```rhai
send_line("enable");
if wait_for("Password:", 10) {
    send_line(ask_password("Enable password"));
}
if wait_for("#", 10) {
    send_line("terminal length 0");
    send_line("show running-config");
} else {
    notify("Did not get the enable prompt");
}
```

等待 Shell 提示符后依次执行多条命令：

```rhai
let prompt = `${USER}@`;
for command in ["sudo apt update", "apt list --upgradable"] {
    wait_for(prompt, 30);
    send_line(command);
}
notify("Done");
```

弹窗询问要部署的分支并等待执行完成：

```rhai
let target = ask("Deploy which branch?");
send_line(`./deploy.sh ${target}`);
if wait_for("Deployed", 600) {
    notify(`${target} is deployed on ${SESSION_NAME}`);
} else {
    notify("Deploy did not finish within 10 minutes");
}
```

Rhai 支持常规语法：`let` 变量、`if`/`else`、`while`、`loop`、`for … in`、`fn` 函数、反引号模板字符串 `${…}`、数组与映射。完整语言文档请参阅 [Rhai book](https://rhai.rs/book/)。

## 安全性说明

脚本仅能调用上述沙箱函数，无法读写本地文件、启动外部程序或发起网络连接。若脚本陷入死循环，可随时点击 **Stop** 或直接关闭标签页终止运行。

脚本无法窥探用户在终端中的键盘输入，`ask_password` 获取的密码也仅传递给当前脚本本身。但请注意：脚本可以向当前终端会话输入任意指令，请仅运行您信任的脚本。
