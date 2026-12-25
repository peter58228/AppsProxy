use std::sync::atomic::{AtomicU8, Ordering};

use appsproxy_core::config::Language;

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn set(language: Language) {
    LANGUAGE.store(matches!(language, Language::English) as u8, Ordering::Relaxed);
}

pub fn language() -> Language {
    if LANGUAGE.load(Ordering::Relaxed) == 1 {
        Language::English
    } else {
        Language::SimplifiedChinese
    }
}

pub fn tr(text: &str) -> &str {
    if language() == Language::English {
        return text;
    }
    match text {
        "Overview" => "概览",
        "Rules" => "规则",
        "Proxies" => "代理",
        "Chains" => "链式代理",
        "Connections" => "连接",
        "Log" => "日志",
        "Settings" => "设置",
        "Add rule" => "添加规则",
        "Add proxy" => "添加代理",
        "Add chain" => "添加链式代理",
        "Start" => "启动",
        "Stop" => "停止",
        "Check proxies" => "检查代理",
        "Later" => "稍后",
        "What's new" => "更新内容",
        "Copy" => "复制",
        "Clear" => "清空",
        "Test" => "测试",
        "Testing" => "测试中",
        "Edit" => "编辑",
        "Duplicate" => "复制",
        "Delete" => "删除",
        "Move up" => "上移",
        "Move down" => "下移",
        "Apply" => "应用",
        "Revert" => "还原",
        "Save" => "保存",
        "Cancel" => "取消",
        "Back" => "返回",
        "Import" => "导入",
        "Credentials" => "凭据",
        "Check selected" => "检查所选",
        "Check now" => "立即检查",
        "Checking" => "检查中",
        "Downloading" => "下载中",
        "Update and restart" => "更新并重启",
        "Name" => "名称",
        "Type" => "类型",
        "Host" => "主机",
        "Port" => "端口",
        "Address" => "地址",
        "Status" => "状态",
        "Exit IP" => "出口 IP",
        "Location" => "位置",
        "Latency" => "延迟",
        "Programs" => "程序",
        "Matches" => "匹配条件",
        "Route" => "路由",
        "Action" => "动作",
        "Through" => "通过",
        "Destinations" => "目标地址",
        "Ports" => "端口",
        "Transport" => "传输协议",
        "Username" => "用户名",
        "Password" => "密码",
        "Certificate" => "证书",
        "Cable" => "连线颜色",
        "Enable" => "启用",
        "Enabled" => "启用",
        "Disabled" => "已禁用",
        "On" => "启用",
        "Off" => "关闭",
        "Search rules" => "搜索规则",
        "Search proxies" => "搜索代理",
        "Search chains" => "搜索链式代理",
        "Search connections" => "搜索连接",
        "Search log" => "搜索日志",
        "Direct" => "直连",
        "Block" => "阻止",
        "Blocked" => "已阻止",
        "Proxy" => "代理",
        "Not checked" => "未检查",
        "No answer" => "无响应",
        "Missing proxy" => "代理不存在",
        "Proxy disabled" => "代理已禁用",
        "Disable" => "禁用",
        "Turn on" => "启用",
        "Turn off" => "禁用",
        "Show match order" => "显示匹配顺序",
        "Language" => "语言",
        "Simplified Chinese" => "简体中文",
        "English" => "English",
        "Leak protection" => "泄漏防护",
        "Startup" => "启动",
        "Proxy check" => "代理检查",
        "Logging" => "日志记录",
        "Updates" => "更新",
        "Maintenance" => "维护",
        "Open data folder" => "打开数据目录",
        "Remove kill switch filters" => "移除断网保护筛选器",
        "Show closed" => "显示已关闭连接",
        "Running programs" => "正在运行的程序",
        "Which program leaves through which proxy, and from which IP" => "查看每个程序通过哪个代理以及使用哪个出口 IP。",
        "Proxies in a row: the first is reached directly, the last one connects to the destination." => {
            "代理按顺序连接：先连接第一个节点，由最后一个节点访问目标。"
        }
        "What is connected right now, and through which route" => "查看当前连接及其使用的路由。",
        "Newest first" => "最新日志优先显示。",
        "First match wins. Programs no rule matches connect directly." => {
            "按从上到下顺序匹配，首个匹配规则生效；未匹配的程序将直接连接。"
        }
        "Where traffic goes out. Each proxy has a cable colour used everywhere it appears." => {
            "管理流量出口；每个代理都有贯穿界面的连线颜色。"
        }
        "Changes apply when you press Apply; some restart redirection." => "按“应用”后保存更改；部分设置会重启流量转发。",
        "No rules yet. Add rule sends a program through a proxy." => "还没有规则。添加规则后可让指定程序通过代理。",
        "No rule matches the search." => "没有符合搜索条件的规则。",
        "No proxies yet. Add proxy, or import them from ProxyCap." => "还没有代理。请添加代理或从 ProxyCap 导入。",
        "No proxy matches the search." => "没有符合搜索条件的代理。",
        "Drag the handle to reorder rules. Rule matching follows this order." => "拖动手柄可调整规则顺序；规则匹配将遵循此顺序。",
        "Drag sorting is available only in match order with no search filter." => "只有在匹配顺序且未搜索时才能拖拽排序。",
        "Resolve locally" => "本地解析例外",
        "Resolve host names through the proxy (needs DNS mode Fake IP)" => "通过代理解析域名",
        "When enabled, domain names are resolved by the proxy instead of your local DNS. Fake IP DNS mode must be enabled. Add names that must use local DNS under Local resolution exceptions." => {
            "启用后，域名将交给代理服务器解析，避免通过本机 DNS 查询。此功能需要在设置中启用 Fake IP DNS 模式。需要本机解析的域名可填写在下方“本地解析例外”中。"
        }
        "Enter domain names that should use local DNS instead of proxy resolution, one per line. Wildcards are supported, for example *.corp.example, .lan, or printer. The resolved IP is still reached through the proxy." => {
            "填写不通过代理解析的域名，每行一个。支持通配符，例如 *.corp.example、.lan、printer。这些域名会由本机 DNS 解析，再通过代理连接。"
        }
        "Choose which programs this rule applies to, one per line. Enter an executable name, full path, or wildcard. Leave empty to match every program. You can also choose from Running programs." => {
            "指定此规则适用的程序，每行一个。可以填写可执行文件名、完整路径或通配符；留空表示所有程序。也可以点击“正在运行的程序”进行选择。"
        }
        "Choose which destinations this rule applies to, one per line. Domain wildcards, domain suffixes, IP addresses, CIDR networks, and IP ranges are supported. Leave empty to match every destination." => {
            "指定此规则适用的目标地址，每行一个。支持域名通配符、域名后缀、IP、CIDR 和 IP 范围；留空表示所有目标。例如 *.youtube.com、.example.com、10.0.0.0/8。"
        }
        "DNS mode" => "DNS 模式",
        "Fake IP range" => "Fake IP 范围",
        "Fake IP for" => "使用 Fake IP",
        "Never fake" => "不使用 Fake IP",
        "Upstream DNS" => "上游 DNS",
        "Every (minutes)" => "间隔（分钟）",
        "Lookup service" => "查询服务",
        "Connect timeout (s)" => "连接超时（秒）",
        "UDP idle timeout (s)" => "UDP 空闲超时（秒）",
        "Relay port" => "中继端口",
        "Resolver port" => "解析器端口",
        "Strict mode: nothing leaves directly unless the rules allow it" => "严格模式：只有规则明确允许时才可直连",
        "Kill switch: proxied programs stay offline whenever AppsProxy isn't redirecting" => {
            "断网保护：AppsProxy 未转发时，使用代理的程序保持离线"
        }
        "Start redirecting when AppsProxy opens" => "打开 AppsProxy 时启动转发",
        "Start with Windows (elevated, no prompt)" => "随 Windows 启动（以管理员权限运行且不提示）",
        "Start in the tray" => "启动后最小化到托盘",
        "Also look up your own IP (needed to spot leaking proxies)" => "同时查询本机出口 IP（用于发现代理泄漏）",
        "Block proxies whose exit IP is your own until they are fixed" => "代理出口与本机 IP 相同时暂停使用，直到问题修复",
        "Notify when a proxy goes down, comes back or starts leaking" => "代理离线、恢复或发生泄漏时通知",
        "Redirect UDP (SOCKS5 UDP ASSOCIATE)" => "转发 UDP（SOCKS5 UDP ASSOCIATE）",
        "Add a Windows Firewall rule for the relay" => "为中继添加 Windows 防火墙规则",
        "List direct connections under Connections" => "在连接页面显示直连连接",
        "Verbose log (every connection)" => "详细日志（记录每个连接）",
        _ => text,
    }
}
