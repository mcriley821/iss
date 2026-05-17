mod commands;
mod display;
mod models;
mod search;
mod store;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand)]
enum Cmd {
    New {
        #[arg(short, long)]
        title: String,
        #[arg(short, long)]
        desc: Option<String>,
        #[arg(short = 'g', long)]
        tag: Vec<String>,
    },
    Delete {
        id: u32,
    },
    List {
        #[arg(short = 'g', long)]
        tag: Option<String>,
        #[arg(short, long, default_value = "open")]
        status: String,
    },
    Show {
        id: u32,
    },
    Close {
        id: u32,
    },
    Reopen {
        id: u32,
    },
    Comment {
        id: u32,
        #[arg(short, long)]
        text: Option<String>,
    },
    Tag {
        id: u32,
        tag: String,
    },
    Untag {
        id: u32,
        tag: String,
    },
    Search {
        query: String,
    },
    Edit {
        id: u32,
        #[arg(short, long)]
        title: Option<String>,
        #[arg(short, long)]
        desc: Option<String>,
    },
}

#[derive(clap::Parser)]
#[command(name = "iss")]
#[command(about = "Local issue tracker", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Cmd,
}

fn main() -> Result<()> {
    use clap::Parser;

    let args = Args::parse();
    let mut store = store::load()?;

    match args.command {
        Cmd::New { title, desc, tag } => commands::new::run(&mut store, title, desc, tag)?,
        Cmd::Delete { id } => commands::delete::run(&mut store, id)?,
        Cmd::List { tag, status } => commands::list::run(&store, tag, status)?,
        Cmd::Show { id } => commands::show::run(&store, id)?,
        Cmd::Close { id } => commands::close::run(&mut store, id)?,
        Cmd::Reopen { id } => commands::reopen::run(&mut store, id)?,
        Cmd::Comment { id, text } => commands::comment::run(&mut store, id, text)?,
        Cmd::Tag { id, tag } => commands::tag::add(&mut store, id, tag)?,
        Cmd::Untag { id, tag } => commands::tag::remove(&mut store, id, tag)?,
        Cmd::Search { query } => commands::search::run(&store, query)?,
        Cmd::Edit { id, title, desc } => commands::edit::run(&mut store, id, title, desc)?,
    }

    Ok(())
}
