use crate::models::{Issue, Status};
use colored::*;

pub fn print_list(issues: &[&Issue]) {
    if issues.is_empty() {
        println!("No issues found.");
        return;
    }

    for issue in issues {
        let status_str = match issue.status {
            Status::Open => "[open]".green().to_string(),
            Status::Closed => "[closed]".dimmed().to_string(),
        };

        let tags_str = if issue.tags.is_empty() {
            String::new()
        } else {
            format!("[{}]", issue.tags.join(","))
        };

        let title = match issue.status {
            Status::Open => issue.title.normal(),
            Status::Closed => issue.title.dimmed(),
        };

        println!("#{} {}  {}  {}", issue.id, status_str, tags_str, title);
    }
}

pub fn print_issue(issue: &Issue) {
    let status = match issue.status {
        Status::Open => "open".green().to_string(),
        Status::Closed => "closed".red().to_string(),
    };

    println!("Issue #{}", issue.id);
    println!("Status: {}", status);
    println!("Title: {}", issue.title);
    println!("Description: {}", issue.description);
    println!(
        "Tags: {}",
        if issue.tags.is_empty() {
            "none".to_string()
        } else {
            issue.tags.join(",")
        }
    );
    println!("Created: {}", issue.created_at);

    if !issue.comments.is_empty() {
        println!("\nComments:");
        for comment in &issue.comments {
            println!(
                "  [#{}] {}: {}",
                comment.id, comment.created_at, comment.body
            );
        }
    }
}

pub fn print_search_results(issues: &[&Issue], query: &str) {
    if issues.is_empty() {
        println!("No matches found for: {}", query);
        return;
    }

    println!("Found {} issue(s):\n", issues.len());
    for issue in issues {
        let status_str = match issue.status {
            Status::Open => "[open]".green().to_string(),
            Status::Closed => "[closed]".dimmed().to_string(),
        };

        let tags_str = if issue.tags.is_empty() {
            String::new()
        } else {
            format!("[{}]", issue.tags.join(","))
        };

        let title = match issue.status {
            Status::Open => highlight_match(&issue.title, query).normal(),
            Status::Closed => highlight_match(&issue.title, query).dimmed(),
        };

        println!("#{} {}  {}  {}", issue.id, status_str, tags_str, title);
    }
}

fn highlight_match(text: &str, query: &str) -> String {
    let q_lower = query.to_lowercase();
    let text_lower = text.to_lowercase();

    if let Some(pos) = text_lower.find(&q_lower) {
        let (before, rest) = text.split_at(pos);
        let (matched, after) = rest.split_at(query.len());
        format!("{}{}{}", before, matched.yellow(), after)
    } else {
        text.to_string()
    }
}
