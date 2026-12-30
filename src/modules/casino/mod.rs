#![allow(unreachable_code)] // Suppressing BotCommands warning

mod gain;
mod user;
mod user_database;

use teloxide::{dispatching::UpdateHandler, prelude::*};
use teloxide_macros::BotCommands;

use crate::HandlerError;
use crate::deletion_queue;
use crate::casino::bet_configuration::BetConfiguration;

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

    #[command(aliases = ["a"])]
    All{risk: String},

    Half{risk: String},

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

    #[command(aliases = ["s"])]
    Share{args: String},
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

    let sender = if let Some(sender) = &msg.from {sender}
    else {return Ok(())};

    log::info!("Received message from {} (id={}): \"{}\"", sender.first_name, msg.id, msg.text().unwrap_or("(empty)"));

    if msg.chat.id.0.to_string() != std::env::var("CHAT_ID").unwrap() {
        log::warn!("Ignoring message from different chat: chat_id={}", msg.chat.id.0);
        return Ok(());
    }

    deletion_queue::push_to_queue(deletion_queue.clone(), msg.chat.id, msg.id).await;

    let mut db = db.write().await;

    db.update_time_on_top();

    let user_info = UserAccountInfo {
        id: sender.id.0,
        handle: sender.mention(),
        name: sender.full_name().to_string(),
    };

    let response: String =
    {
        let user =
        if let Some(user) = db.get_user_mut(sender.id.0) {
            user.update_activity();
            user.update_info(user_info);
            user
        }
        else {
            log::info!("Adding new user: {}", user_info.name.clone());
            db.add_user(user_info);
            db.save().expect("Error saving database");

            bot.send_message(msg.chat.id, text::WELCOME).await?;
            return Ok(());
        };

        match command {
            CasinoCommand::Top => db.display_top(),
            CasinoCommand::TopTime => db.display_top_time(),
            CasinoCommand::TopRecord => db.display_top_max(),
            CasinoCommand::Gain => user.gain(),
            CasinoCommand::Bal => user.display_balance(),
            CasinoCommand::Help => text::HELP.to_string(),

            CasinoCommand::Bet{args}=> {
                match BetConfiguration::parse(&args) {
                    Ok(bet_config) => user.bet(bet_config),
                    Err(error_message) => error_message,
                }
            }
            CasinoCommand::All{risk}=> {
                match BetConfiguration::all(&risk) {
                    Ok(bet_config) => user.bet(bet_config),
                    Err(error_message) => error_message,
                }
            }
            CasinoCommand::Half{risk}=> {
                match BetConfiguration::half(&risk) {
                    Ok(bet_config) => user.bet(bet_config),
                    Err(error_message) => error_message,
                }
            }

            CasinoCommand::Share{args} => {
                match args.parse::<i64>() {
                    Ok(amount) => db.share(sender.id.0, amount).expect("User is in database"),
                    Err(_e) => format!("⚠️ Использование:\n/share [количество]"),
                }
            },

            CasinoCommand::Info{handle} =>
                if handle.is_empty() {
                    user.display_info()
                }
                else if let Some(found_user) = db.search_user_by_handle(&handle) {
                    found_user.display_info()
                }
                else {text::USER_NOT_FOUND.to_string()}
            
        }
    };

    deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &response).await?;

    db.save().expect("Error saving database");
    log::info!("Saved database");

    Ok(())
}

