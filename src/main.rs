mod modules;

use std::sync::Arc;
use tokio::sync::RwLock;
use std::error::Error;
use teloxide::{dispatching::UpdateHandler, prelude::*};
use tokio::task::JoinHandle;
use std::path::PathBuf;

use modules::casino;

pub type HandlerError = Box<dyn Error + Send + Sync>;

pub mod time;
pub mod deletion_queue;
pub mod config;

use deletion_queue::deletion_worker;

type CasinoDB = Arc<RwLock<casino::UserDatabase>>;

/// Setting up handlers (so that modules can react to telegram updates)
fn handlers() -> UpdateHandler<HandlerError> {
    dptree::entry()
        // Handling commands
        .branch(modules::casino::handler())

        // Handling reactions
        .branch(Update::filter_message_reaction_updated().endpoint(deletion_queue::reaction_handler))

        // Handling replies
        .branch(Update::filter_message().endpoint(deletion_queue::message_handler))
}

#[tokio::main]
async fn main() -> Result<(), HandlerError> {
    env_logger::init();
    log::info!("Running {} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));

    log::info!("CHAT_ID={}", std::env::var("CHAT_ID").expect("Provide CHAT_ID in env"));

    let conf = config::get();
    log::info!("{:?}", conf);

    let bot = Bot::from_env();
    log::info!("Bot setup done");

    bot.delete_webhook()
        .drop_pending_updates(true)
        .send()
        .await
        .expect("Couldn't discard pending updates");

    log::info!("Discarded old messages");

    let deletion_queue: deletion_queue::DeletionQueue = Arc::default();

    // For async background tasks of all modules that need it
    let tasks: Vec<JoinHandle<()>> = vec![
        // tokio::spawn(modules::casino::run(bot.clone())),
        tokio::spawn(deletion_worker(bot.clone(), deletion_queue.clone())),
    ];

    let casino_db_path = parent_directory().join("casinodb.json");
    let casino_db = Arc::new(RwLock::new(
        casino::UserDatabase::load_or_create(&casino_db_path).expect("Failed to load database")
    ));

    log::info!("Loaded database from {}", casino_db_path.display());
    log::info!("BOT IS RUNING");

    Dispatcher::builder(bot, handlers())
        .dependencies(dptree::deps![casino_db, deletion_queue])
        .build()
        .dispatch()
        .await;

    for task in tasks {
        task.await?;
    }

    Ok(())
}

/// Returns the directory of the executable file
pub fn parent_directory() -> PathBuf {
    std::env::current_exe()
        .expect("Couldn't get current executable path")
        .parent().expect("Executable has no parent directory")
        .to_path_buf()
}
