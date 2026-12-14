# Simple static message (translated)
welcome = 欢迎使用 ftlx！

# Message with variable (translated)
hello = 你好！

# Message with plural select (translated)
unread-emails = { $count ->
[one] 你有 { $count } 封未读邮件。
*[other] 你有 { $count } 封未读邮件。
}

# Note: input, status, your-score, your-rank are not defined here
# They will fallback to the template (en/app.ftl) values
