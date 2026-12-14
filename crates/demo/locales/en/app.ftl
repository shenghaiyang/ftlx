# Simple static message
welcome = Welcome to ftlx!

# Message with variable
hello = Hello, { $userName }!

# Message with plural select
unread-emails = { $count ->
[one] You have { $count } unread email.
*[other] You have { $count } unread emails.
}

your-score = { NUMBER($score, minimumFractionDigits: 1) ->
[0.0]   You scored zero points. What happened?
*[other] You scored { NUMBER($score, minimumFractionDigits: 1) } points.
}

your-rank = { NUMBER($pos, type: "ordinal") ->
[1] You finished first!
[one] You finished {$pos}st
[2] You finished {$pos}nd
[two] You finished {$pos}nd
[few] You finished {$pos}rd
*[other] You finished {$pos}th
}

# Message with attributes
input =
    .placeholder = Enter your name
    .title = Name Input

# Message with string select
status = { $state ->
[online] User is online
[offline] User is offline
*[unknown] Status unknown
}
