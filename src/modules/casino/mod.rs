#![allow(unreachable_code)] // Suppressing BotCommands warning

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

#[derive(Clone, BotCommands)]
#[command(rename_rule = "lowercase")]
enum CasinoCommand {
    Bet{args: String},
    Top,
    Gain,
    Bal,
    Info{handle: String},
    Help,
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
                    Ok(bet_config) => {
                        deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &user.bet(bet_config)).await?;
                    },
                    Err(error_message) => {
                        deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &error_message).await?;
                        return Ok(());
                    },
                }
            }
            CasinoCommand::Top =>{
                deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &db_guard.display_top()).await?;
                return Ok(());
            }
            CasinoCommand::Gain =>{
                deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &user.gain()).await?;
            }
            CasinoCommand::Bal =>{
                deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &user.display_balance()).await?;
                return Ok(());
            }
            CasinoCommand::Info{handle} =>{
                let result_info =
                if handle.is_empty() {
                    user.display_info()
                }
                else if let Some(found_user) = db_guard.search_user_by_handle(&handle) {
                    found_user.display_info()
                }
                else {
                    text::USER_NOT_FOUND.to_string()
                };

                deletion_queue::send_message(deletion_queue, bot, msg.chat.id, &result_info).await?;

                return Ok(());
            }
            CasinoCommand::Help => {
                deletion_queue::send_message(deletion_queue, bot, msg.chat.id, text::HELP).await?;
            }
        }
    }
    db_guard.save().expect("Error saving database");
    log::info!("Saved database");
    Ok(())
}

/// "20 50" -> BetConfiguration {amount: 20, risk: 50}
///
/// Returns error message if fails
fn parse_bet_args(args: &str) -> Result<BetConfiguration, String> {
    let mut parts = args.split_whitespace();

    if let (Some(Ok(amount)), Some(Ok(risk))) = (
        parts.next().map(str::parse::<i64>),
        parts.next().map(str::parse::<u64>),
    ) && parts.next().is_none()
    {
        BetConfiguration::new(amount, risk)
    }
    else {
        Err(text::USAGE.to_string())
    }
}

// pub async fn run(bot: Bot) {
//
// }
