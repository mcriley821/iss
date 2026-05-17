---
name: iss
description: Local git-repo issue tracker. Use the `iss` CLI to log bugs, create tasks, manage issues, close completed work. Stores data in `.tasks.json` at repo root—works from anywhere inside the repo, no server needed. Automatically use this skill whenever the user mentions bugs, issues, tasks, TODOs, defects, tracking work, or problem management in ANY project. Trigger on: "log a bug", "create an issue", "what's open", "close that", "tag this", "search for...", "mark done", or any phrase about issue/task/bug management. Even if user doesn't name `iss`, if they want to track or manage work, use this skill to run the appropriate `iss` command.
compatibility: requires `iss` CLI installed and in PATH; must be run inside a git repository
---

# Using the `iss` CLI

The `iss` tool is a local, repo-scoped issue tracker — no server, no cloud, just a `.tasks.json` file at your git repo root. Work from anywhere inside the repo.

## Quick reference

### Create issues
```bash
iss new --title "Fix login bug" --desc "OAuth tokens not refreshing" --tag bug --tag auth
iss new --title "Refactor auth module"  # desc is optional
```

### List and filter
```bash
iss list                     # open issues (default)
iss list --status all        # all statuses
iss list --tag bug           # only bug-tagged issues
iss list --tag feature       # filter by any tag
```

### Show details
```bash
iss show 1                   # see full issue + all comments
```

### Status transitions
```bash
iss close 1                  # mark as closed (completed/fixed)
iss reopen 1                 # revert to open
```

### Tagging
```bash
iss tag 1 priority-high      # add a tag
iss untag 1 bug              # remove a tag
```

### Comments
```bash
iss comment 1 --text "Fixed in v1.2.3"  # quick inline comment
iss comment 1                            # opens $EDITOR to write a longer comment
```

### Search
```bash
iss search "OAuth"           # case-insensitive search across titles, descriptions, comments, tags
```

### Delete
```bash
iss delete 1                 # permanently remove issue (irreversible)
```

### Edit
```bash
iss edit 1                   # opens $EDITOR with JSON: { "title": "...", "description": "..." }
iss edit 1 --title "New title"
iss edit 1 --desc "New description"
iss edit 1 --title "X" --desc "Y"  # both can be passed together
```

## Contextual usage

| User intent | Command |
|-------------|---------|
| "There's a bug where..." | `iss new --title "..." --desc "..." --tag bug` |
| "Remember to..." / "Don't forget..." | `iss new --title "..."` |
| "What are we working on?" | `iss list` |
| "That's done" / "Fixed" / "Completed" | `iss close <id>` |
| "What was that issue about?" | `iss show <id>` |
| "Find issues related to X" | `iss search "X"` |

## Output interpretation

Each `iss list` output looks like:
```
#1 [open][bug, auth]  Fix login bug
#2 [closed][feature]  Refactor auth module
```

Format: `#<id> [<status>][<tags>] <title>`

- `[open]` = not yet done
- `[closed]` = completed/fixed
- Tags help organize and filter

## Behavior guidelines

**Before running any `iss` command:**
1. Confirm `iss` is installed: if the command is not found, tell the user and stop.
2. Confirm we're inside a git repository: if `iss` errors about `.git`, warn the user.

**After `iss new`:**
- Report back the newly-created issue ID so the user can reference it in conversation.
- Example: "Created issue #5: Fix login bug"

**After `iss list`:**
- If there are issues, offer to show details on any of them with `iss show <id>`.
- If the list is empty, mention that.

**Destructive operations:**
- `iss delete` is irreversible. Always ask for explicit confirmation before running it.
- Never guess or assume the user wants to delete something.

**Editor-based operations:**
- `iss edit <id>` and `iss comment <id>` (without `--text`) both open `$EDITOR`.
- They require an interactive terminal. If running in a headless environment, use `--title`/`--desc` flags for edit, or `--text` flag for comment instead.

## Common workflows

### Bug tracking
```bash
iss new --title "Login fails on iOS" --desc "Tested on iPhone 14, iOS 17" --tag bug --tag ios
# ... time passes, issue is fixed ...
iss close 5
iss comment 5 --text "Fixed in v2.1.0"
```

### Feature planning
```bash
iss new --title "Dark mode support" --tag feature --tag enhancement
iss tag 1 priority-high
iss list --tag feature
```

### Searching by context
```bash
iss search "memory leak"      # find all issues mentioning memory issues
iss list --tag performance   # all perf-related work
```

## Tips

- **Tag consistently**: Establish a convention in your repo. Examples: `bug`, `feature`, `chore`, `docs`, `priority-high`, `priority-low`, `blocked`, `reviewed`.
- **Search is powerful**: it looks in titles, descriptions, comments, and even tags. Use it liberally.
- **Comments for progress**: Use `iss comment` to leave notes as you work on an issue.
- **Close when done**: Closing an issue clears it from the default `iss list` view, keeping focus on active work.

## Troubleshooting

### "iss: command not found"
The `iss` CLI is not installed or not in your PATH. Install it, build it from source, or check that the binary is accessible from your shell.

### "Not in a git repository"
`iss` stores `.tasks.json` at the git repo root. The command must be run from inside a git repo. Navigate to your project directory and try again.

### "Can't find .tasks.json / empty file"
New repos start with an empty `.tasks.json`. Run `iss new --title "..."` to create the first issue. The file is created automatically on first write.

### "Edit command hangs"
When running `iss edit <id>` or `iss comment <id>` (without `--text`), they open `$EDITOR`. If the editor doesn't appear, check:
- Is `$EDITOR` or `$VISUAL` set? (e.g., `export EDITOR=nano`)
- Is the editor available? Try `which nano` or `which vi`
- Fallback: use `--title`/`--desc` flags for edit, or `--text` for comment instead

### "Changes not saved"
`iss` writes atomically to `.tasks.json.tmp` then renames. If it errors mid-save, you'll get an error message. Check disk space and file permissions in the repo root.

### "JSON format for edit"
When `iss edit <id>` opens your editor, you'll see:
```json
{
  "title": "current issue title",
  "description": "current issue description"
}
```
Edit the strings, save the file, close the editor. The tool reads it back and validates JSON.
