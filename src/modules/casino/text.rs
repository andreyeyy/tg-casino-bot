
pub const WELCOME: &str = "👋 Привет! Твой баланс: $0.\nТыкай /gain чтоб получить денег!";

pub const BET_USAGE: &str = "⚠️ Использование команды:\n/bet [сумма] [риск]";
pub const ALL_USAGE: &str = "⚠️ Использование команды:\n/all [риск]";
pub const HALF_USAGE: &str = "⚠️ Использование команды:\n/half [риск]";

pub const USER_NOT_FOUND: &str = "⚠️ Пользователь не найден";
pub const MIN_BET_AMOUNT: &str = "⚠️ Минимальная ставка это $1.";
pub const INVALID_RISK: &str = "⚠️ Риск должен быть от 20 до 99\n(20 = маленький риск, 99 = большой риск)";
pub const NO_ACTIVE_USERS: &str = "⚠️ Нету активных пользователей";

pub const HELP: &str = "
    /gain - Получить денег\n\
    /bet [сумма] [риск] - Поставить ставку\n\
    /bal - Узнать свой баланс\n\
    /share [количество] - Раздать денег всем активным игрокам\n\
    /info [игрок] - Статистика игрока\n\n\
    /top - Показать топ игроков\n\
    /toptime - Показать топ игроков по времени на первом месте\n\
    /toprecord - Показать топ игроков по рекорду\
    ";



/// 25330025 -> $25,330,025
pub fn format_money(amount: i64) -> String {
    let mut result = String::new();

    if amount < 0 {
        result.push('-');
    }
    let amount = amount.abs();

    result.push('$');

    let mut reverse_buffer = String::new();
    for (i, digit) in amount.to_string().chars().rev().enumerate() {
        reverse_buffer.push(digit);

        if i % 3 == 2 {
            reverse_buffer.push(',');
        }
    }
    if reverse_buffer.chars().last() == Some(',') {
        reverse_buffer.pop().unwrap();
    }

    result.push_str(&reverse_buffer.chars().rev().collect::<String>());

    result
}

/// Returns congratulations message for winning/losing 'amount'
pub fn bet_message(amount: i64) -> String {
    let formatted_amount_abs = format_money(amount.abs());
    if amount > 10_000_000 {
        format!("🌑🌘🌗🌕🌓🌒🌑\nС̷̺̰̺̩̠͕̭͈̮̈́̒̅̋̅͗̈͘В̷̰̑̆̔̿̎̽̈́͠Ё̷͔̦̤̣̟̬̪͔̯́̿͛́Р̵̫͛̏̇̾̏̑̄̽̀̎͠Х̶̬̭̱̤̳̱̞͚̼̟̉̑̽̌́̒̓̐̍̔ ̷̹̱́̓͐̎͆̒̅̚͝͝О̶̨͓̩̩͌̅̃̅̇͘М̶̀͒́͂͐̀̾̕͜ͅЕ̷̟̼͎̉̂͛̎Ѓ̵̢̢̞͓̜͖ͅА̷̟̼̪͉̻̀͠ ̶̢͖̭͙͑̊̌͑̆̔̎͠͝͝Б̸͉̹̤̲̲͉̃̃̇О̵̢̡̥͂́͑̐̀̿̆̓̕Ж̵̨̱̭͙̹͕̇̾̅̃Е̷̜͎͉̗͇̹̥͚̅́̈́͋̄͝С̸̬̰̋̋Т̶̰̥́͌͑̌̉̚В̴̼̳͖̲͓̺̓̅͂̓̀̎͘Е̵̯̗̝̩͙̏̅̑͌̈́̉͑̓͛̚Н̷̡̹̝͓̮͈͖̹̺̀̆̿̈́͋̾͒̊̕Н̶̠͊̂̓͊͊̆͝Ы̸̮̟͉̟͐Й̵̧̡͉̥̫̤͚͈͚̝̈́́͐͗̃̊̊̆̍́͌ ̷͎̩̭͎͎̯̄̏̀̒̿͗́̿͂͝В̷̛̞̩̰̲̼̥̺͎͓̉͌̈́̅̉͑̈́̔͠͝Ы̷̡̛͕̱͎̫̬͓̝͉͐͗́ͅИ̶̡̲̟̮̃̽̃Г̶̡͇͇̫̻̮͗͘Р̵̢̢̛͕̺̬̤͉̖̦̜̰͌̆̅̊̈́͠͠Ы̸̨̼̝̮̭̪̝̽̌͑͂͠͝Ш̴̧̛̬̩̣̏̌̍̎̉̏̚ {}!!!!!\n🌑🌘🌗🌕🌓🌒🌑", formatted_amount_abs)
    }
    else if amount > 1_000_000 {
        format!("🌌🌌🌌🌌🌌🌌🌌\nОМЕГА БЕСКОНЕЧНЫЙ ВЫИГРЫШ БОГА {}!!!!!\n🌌🌌🌌🌌🌌🌌🌌", formatted_amount_abs)
    }
    else if amount > 100_000 {
        format!("🟩💥🟩💥🟩💥🟩\nГАЛАКТИЧЕСКИЙ ВЫИГРЫШ {}!!!!!\n🟩💥🟩💥🟩💥🟩", formatted_amount_abs)
    }
    else if amount > 10_000 {
        format!("🟩🟩🟩 УЛЬТРА ВЫИГРЫШ {}!!! 🟩🟩🟩", formatted_amount_abs)
    }
    else if amount > 1_000{
        format!("🟩🟩 Ты выиграл {}!!! 🟩🟩", formatted_amount_abs)
    }
    else if amount >= 0{
        format!("🟩 Ты выиграл {}!", formatted_amount_abs)
    }
    else {
        format!("🟥 Ты проиграл {}...", formatted_amount_abs)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_money1() {
        assert_eq!(format_money(0), "$0");
    }
    #[test]
    fn format_money2() {
        assert_eq!(format_money(1), "$1");
    }
    #[test]
    fn format_money3() {
        assert_eq!(format_money(1_000), "$1,000");
    }
    #[test]
    fn format_money4() {
        assert_eq!(format_money(10_000), "$10,000");
    }
    #[test]
    fn format_money5() {
        assert_eq!(format_money(100_000), "$100,000");
    }
    #[test]
    fn format_money6() {
        assert_eq!(format_money(1_234_567), "$1,234,567");
    }
    #[test]
    fn format_money7() {
        assert_eq!(format_money(-1_234_567), "-$1,234,567");
    }
}


