# Simple static message (translated)
welcome = Добро пожаловать в ftlx!

# Message with variable (translated)
hello = Привет, { $userName }!

# Message with plural select
# Russian uses four CLDR categories: one / few / many / other
unread-emails = { $count ->
[one] У вас { $count } непрочитанное письмо.
[few] У вас { $count } непрочитанных письма.
[many] У вас { $count } непрочитанных писем.
*[other] У вас { $count } непрочитанного письма.
}

# Message with attributes (translated)
input =
    .placeholder = Введите ваше имя
    .title = Ввод имени

# Message with string select (translated)
status = { $state ->
[online] Пользователь в сети
[offline] Пользователь не в сети
*[unknown] Статус неизвестен
}

# Note: your-score, your-rank are not defined here
# They will fallback to the template (en/app.ftl) values
