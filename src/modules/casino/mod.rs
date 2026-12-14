#![allow(unreachable_code)] // Suppressing BotCommands warning

mod gain;
mod user;
mod user_database;

use teloxide::{dispatching::UpdateHandler, prelude::*};
use teloxide_macros::BotCommands;

use crate::HandlerError;
use crate::deletion_queue;
use crate::casino::bet_configuration::{BetConfiguration, BetAmount};

mod text;
mod bet_configuration;

pub use user_database::*;
pub use user::*;
pub use gain::*;

#[derive(Clone, BotCommands)]
#[command(rename_rule = "lowercase")]
enum CasinoCommand {
    #[command(aliases = ["b"])]
    Bet{args: String},

    #[command(aliases = ["g"])]
    Gain,

    Bal,

    #[command(aliases = ["i"])]
    Info{handle: String},

    #[command(aliases = ["h"])]
    Help,

    #[command(aliases = ["t"])]
    Top,

    #[command(aliases = ["tt"])]
    TopTime,

    #[command(aliases = ["tr"])]
    TopRecord,

}

pub fn handler() -> UpdateHandler<HandlerError> {
    Update::filter_message()
        .filter_command::<CasinoCommand>()
        .endpoint(handle)
}

async fn handle(bot: Bot,
        msg: Message,
        command: CasinoCommand,
        db: crate::CasinoDB,
        deletion_queue: crate::deletion_queue::DeletionQueue) 
        -> Result<(), HandlerError> {

    let sender = if let Some(sender) = &msg.from {
        sender
    }
    else {return Ok(())};
    log::info!("Received message from {} (id={}): \"{}\"", sender.first_name, msg.id, msg.text().unwrap_or("(empty)"));

    if msg.chat.id.0.to_string() != std::env::var("CHAT_ID").unwrap() {
        log::warn!("Ignoring message from different chat: chat_id={}", msg.chat.id.0);
        return Ok(());
    }

    deletion_queue::push_to_queue(deletion_queue.clone(), msg.chat.id, msg.id).await;

    let mut db_guard = db.write().await;

    db_guard.update_time_on_top();

    let user_info = UserAccountInfo {
        id: sender.id.0,
        handle: sender.mention(),
        name: sender.full_name().to_string(),
    };

    let (response, save_db): (String, bool) =
    {
        let user =
        if let Some(user) = db_guard.get_user_mut(sender.id.0) {
            user.update_info(user_info);
            user
        }
        else {
            log::info!("Adding new user: {}", user_info.name.clone());
            db_guard.add_user(user_info);
            db_guard.save().expect("Error saving database");

            bot.send_message(msg.chat.id, text::WELCOME).await?;
            return Ok(());
        };

        match command {
            CasinoCommand::Bet{args}=> {
                match parse_bet_args(&args) {

                    Ok(bet_config) => (user.bet(bet_config), true),
                    Err(error_message) => (error_message, false),

                }
            }
            CasinoCommand::Top => (db_guard.display_top(), false),
            CasinoCommand::TopTime => (db_guard.display_top_time(), false),
            CasinoCommand::TopRecord => (db_guard.display_top_max(), false),
            CasinoCommand::Gain => (user.gain(), true),
            CasinoCommand::Bal => (user.display_balance(), false),

            CasinoCommand::Info{handle} =>{
                (if handle.is_empty() {
                    user.display_info()
                }
                else if let Some(found_user) = db_guard.search_user_by_handle(&handle) {
                    found_user.display_info()
                }
                else {
                    text::USER_NOT_FOUND.to_string()
                }, false)
            }
            CasinoCommand::Help => (text::HELP.to_string(), false),
        }
    };

    deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &response).await?;

    if save_db {
        db_guard.save().expect("Error saving database");
        log::info!("Saved database");
    }

    Ok(())
}

/// "20 50" -> BetConfiguration {amount: 20, risk: 0.50}
///
/// Returns error message if fails
fn parse_bet_args(args: &str) -> Result<BetConfiguration, String> {
    let parts: Vec<&str> = args.split_whitespace().collect();

    if parts.len() != 2 {
        return Err(text::USAGE.to_string());
    }

    let risk: u64 = parts[1].parse().map_err(|_e| text::USAGE.to_string())?;

    if parts[0] == "all" {
        return BetConfiguration::new(BetAmount::AllIn, risk);
    }

    let amount: i64 = parts[0].parse().map_err(|_e| text::USAGE.to_string())?;

    BetConfiguration::new(BetAmount::Amount(amount), risk)
}


