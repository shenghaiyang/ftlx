pub mod l10n {
    include!("../target/l10n/_includes.rs");
}

use crate::l10n::about::AboutLocalizations;
use crate::l10n::app::AppLocalizations;
use ftlx::Locale;

fn locale(id: &str) -> Locale {
    Locale::try_from_str(id).expect("valid locale id")
}

fn main() {
    let mut app = AppLocalizations::new(locale("en"));
    let mut about = AboutLocalizations::new(locale("en"));

    for id in ["en", "zh-CN", "ru"] {
        app.set_locale(locale(id));
        about.set_locale(locale(id));

        println!("=== {id} ===");
        print_all(&app, &about);
        print_counts(&app);
        println!();
    }

    println!("=== unknown locale (ja) -> falls back to template locale ===");
    app.set_locale(locale("ja"));
    about.set_locale(locale("ja"));
    print_all(&app, &about);
    print_counts(&app);
}

fn print_all(app: &AppLocalizations, about: &AboutLocalizations) {
    println!("welcome: {}", app.welcome());
    println!("hello: {}", app.hello("Alice"));
    println!("about: {}", about.about());
    println!("input title: {}", app.input_title());
    println!("status: {}", app.status("online"));
    println!("your rank (1): {}", app.your_rank(1));
}

fn print_counts(app: &AppLocalizations) {
    for count in [1, 2, 5, 11, 21, 22, 25, 101] {
        println!("unread ({count}): {}", app.unread_emails(count));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str) -> AppLocalizations {
        AppLocalizations::new(locale(id))
    }

    #[test]
    fn english_messages() {
        let app = app("en");
        assert_eq!(app.welcome(), "Welcome to ftlx!");
        assert_eq!(app.hello("Alice"), "Hello, Alice!");
        assert_eq!(app.input_title(), "Name Input");
        assert_eq!(app.input_placeholder(), "Enter your name");
        assert_eq!(app.status("online"), "User is online");
        assert_eq!(app.status("offline"), "User is offline");
        assert_eq!(app.status("something"), "Status unknown");
    }

    #[test]
    fn english_cardinal_plural() {
        let app = app("en");
        assert_eq!(app.unread_emails(1), "You have 1 unread email.");
        assert_eq!(app.unread_emails(2), "You have 2 unread emails.");
        assert_eq!(app.unread_emails(11), "You have 11 unread emails.");
    }

    #[test]
    fn english_ordinal_select() {
        let app = app("en");
        assert_eq!(app.your_rank(1), "You finished first!");
        assert_eq!(app.your_rank(2), "You finished 2nd");
        assert_eq!(app.your_rank(3), "You finished 3rd");
        assert_eq!(app.your_rank(4), "You finished 4th");
        assert_eq!(app.your_rank(11), "You finished 11th");
        assert_eq!(app.your_rank(21), "You finished 21st");
    }

    #[test]
    fn exact_number_key_beats_category() {
        let app = app("en");
        assert_eq!(app.your_score(0), "You scored zero points. What happened?");
        assert_eq!(app.your_score(1), "You scored 1 points.");
    }

    #[test]
    fn chinese_translations_and_fallback() {
        let app = app("zh-CN");
        assert_eq!(app.welcome(), "欢迎使用 ftlx！");
        // zh-CN/app.ftl drops the `$userName` variable on purpose
        assert_eq!(app.hello("Alice"), "你好！");
        assert_eq!(app.unread_emails(1), "你有 1 封未读邮件。");
        // zh-CN/app.ftl does not define these, they fall back to the template locale
        assert_eq!(app.input_title(), "Name Input");
        assert_eq!(app.status("online"), "User is online");
        assert_eq!(app.your_rank(1), "You finished first!");
    }

    #[test]
    fn russian_plural_categories() {
        let app = app("ru");
        assert_eq!(app.unread_emails(1), "У вас 1 непрочитанное письмо.");
        assert_eq!(app.unread_emails(2), "У вас 2 непрочитанных письма.");
        assert_eq!(app.unread_emails(5), "У вас 5 непрочитанных писем.");
        assert_eq!(app.unread_emails(11), "У вас 11 непрочитанных писем.");
        assert_eq!(app.unread_emails(21), "У вас 21 непрочитанное письмо.");
        assert_eq!(app.unread_emails(22), "У вас 22 непрочитанных письма.");
        assert_eq!(app.unread_emails(101), "У вас 101 непрочитанное письмо.");
    }

    #[test]
    fn russian_term_and_fallback() {
        let about = AboutLocalizations::new(locale("ru"));
        assert_eq!(about.about(), "О ftlx.");
        let app = app("ru");
        assert_eq!(app.status("online"), "Пользователь в сети");
        // your-rank is not translated in ru/app.ftl
        assert_eq!(app.your_rank(1), "You finished first!");
    }

    #[test]
    fn term_reference_in_message() {
        assert_eq!(AboutLocalizations::new(locale("en")).about(), "About ftlx.");
        assert_eq!(
            AboutLocalizations::new(locale("zh-CN")).about(),
            "关于 ftlx。"
        );
    }

    #[test]
    fn set_locale_switches_messages() {
        let mut app = app("en");
        assert_eq!(app.welcome(), "Welcome to ftlx!");
        app.set_locale(locale("zh-CN"));
        assert_eq!(app.welcome(), "欢迎使用 ftlx！");
        app.set_locale(locale("ru"));
        assert_eq!(app.welcome(), "Добро пожаловать в ftlx!");
    }

    #[test]
    fn region_and_script_variants_match_language() {
        assert_eq!(app("zh-TW").welcome(), "欢迎使用 ftlx！");
        assert_eq!(app("zh-Hans-CN").welcome(), "欢迎使用 ftlx！");
        assert_eq!(app("ru-RU").welcome(), "Добро пожаловать в ftlx!");
    }

    #[test]
    fn unknown_locale_falls_back_to_template() {
        let app = app("ja");
        assert_eq!(app.welcome(), "Welcome to ftlx!");
        assert_eq!(app.unread_emails(1), "You have 1 unread email.");
    }
}
