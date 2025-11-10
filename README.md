# 🌀 Jirati

**Jirati** simplifies the Git commit workflow by automatically integrating information from **Jira** issues — such as their titles — into commit messages.  
It can also **suggest AI-generated commit messages** based on your local Git changes, and optionally post a comment on the corresponding Jira issue including the commit ID and message.

---

## 🚀 Features

- 🔗 Automatically detects and uses the Jira issue linked to the current Git branch.  
- 🤖 Generates commit messages using AI based on staged Git changes.  
- 💬 Posts a comment on the related Jira issue containing the commit ID and message.  
- 🔄 Supports automatic **pull** and **push** operations.  
- ✍️ Allows manual, interactive, or AI-generated commits.  

---

## 🧩 Example Usage

### Full automation: AI commit + pull + push + Jira comment

```bash
jirati -a -p -P -j
```

This command will:

- Generate an AI-based commit message.  
- Pull the latest changes from the remote repository.  
- Push the committed changes back to the remote.  
- Add a comment on the corresponding Jira issue with the commit ID and message.  

---

### Manual commit message + pull + push + Jira comment

```bash
jirati -p -P -j -c 'feat: add jirati'
```

This command will:

- Use the provided commit message.  
- Pull and push automatically.  
- Add a Jira comment containing commit details.  

---

## ⚙️ Command-line Options

| Option | Alias | Description |
|--------|--------|-------------|
| `--ai-commit` | `-a` | Generate an AI-based commit message from local Git changes. |
| `--show-title` | `-s` | Display the Jira issue title. |
| `--desc` | `-d` | Display the Jira issue description. |
| `--pull` | `-p` | Pull the latest changes from the remote before committing. |
| `--push` | `-P` | Push the committed changes to the remote repository. |
| `--commit <COMMIT>` | `-c` | Commit with a custom message; if `-a` is used, commits with the AI-generated message. |
| `--interactive-commit` | `-i` | Prompt for a commit message interactively before committing. |
| `--comment-on-jira` | `-j` | Post a comment to the related Jira issue with the commit ID and message. |
| `--remote <REMOTE>` | `-r` | Specify which remote to use for pull/push (defaults to the main one). |
| `--help` | `-h` | Show help information. |
| `--version` | `-V` | Show the tool version. |

---

## 🧠 Typical Workflow Example

```bash
# Work on a branch linked to a Jira issue
git checkout feature/JIRA-123-improve-ux

# Stage your changes
git add .

# Commit, pull, push, and comment on Jira automatically
jirati -a -p -P -j
```

Example output:

```
🔍 Detected Jira issue: JIRA-123 - Improve UX on login page
🤖 Generated commit message: "feat: improve login UX and fix redirect issue"
✅ Changes committed and pushed
💬 Comment added to JIRA-123 with commit ID: 2f4b1c9
```

---

## 🧰 Installation

### From source

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed, then run:

```bash
git clone https://github.com/your-username/jirati.git
cd jirati
cargo install --path .
```

This will build and install `jirati` globally so you can run it from anywhere.

---

## 🦀 Crate Dependencies

Jirati relies on the following crates:

- [**clap**](https://crates.io/crates/clap) — command-line argument parsing  
- [**reqwest**](https://crates.io/crates/reqwest) — HTTP client for Jira API communication  
- [**inquire**](https://crates.io/crates/inquire) — interactive command-line prompts  

---

## 🧾 License

This project is licensed under the **MIT License**.  
See the [LICENSE](./LICENSE) file for more details.

---

## 👤 Author

**Nino Marrazzo**  
Senior PHP Engineer & Junior Rust developer — simplifying daily Git and Jira workflows.
