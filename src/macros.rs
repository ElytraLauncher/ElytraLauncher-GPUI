/// 可本地化错误上下文：首行 `@i18n:<key>`，第二行中文兜底，第三行起技术细节。
macro_rules! common_err_ctx_key {
    ($key: literal, $fmt: literal, $($arg: expr),* $(,)?) => {
        |e| format!("@i18n:{}\n{}\n{}", $key, format!($fmt, $($arg)*), e)
    };
    ($key: literal, $ctx: expr) => {
        |e| format!("@i18n:{}\n{}\n{}", $key, $ctx, e)
    };
}

/// 可本地化 `bail`：首行 key + 中文兜底（可含 `\n` 技术细节）。
macro_rules! bail_key {
    ($key: literal, $($t: tt)*) => {
        return Err(format!("@i18n:{}\n{}", $key, format!($($t)*)))
    };
}

/// 可本地化消息（非 `Result` 路径，如事件负载/状态文本）：首行 `@i18n:<key>`（可带 `?k=v` 参数，前端注入
/// i18n 插值），第二行中文兜底，第三行起技术细节。两段都是 format 模板，可用内联捕获。
macro_rules! keyed_msg {
    ($key: literal, $($t: tt)*) => {
        format!("@i18n:{}\n{}", format!($key), format!($($t)*))
    };
    ($key: expr, $($t: tt)*) => {
        format!("@i18n:{}\n{}", $key, format!($($t)*))
    };
}
