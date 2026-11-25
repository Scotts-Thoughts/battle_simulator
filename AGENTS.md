# Instructions for AI agents

These rules apply to every AI coding agent working in this repository (Claude, Claude Code,
Codex, Copilot and any other). They override any default workflow your tool or session
suggests, including instructions to "develop on a branch", "open a pull request" or "push
when done".

## Git workflow: main only, no branches, no pull requests, no pushing

1. **Work on `main`, always.** Make every change directly on the local `main` branch and
   commit it there. Before you start, check `git branch --show-current`; if it is not `main`,
   stop and tell Scott rather than committing somewhere else.
2. **Never create a branch.** No feature branches, no `claude/...` branches, no worktrees on
   other branches, locally or on GitHub.
3. **Never open a pull request.** Not a draft, not a "small" one, not through the GitHub web
   UI, `gh`, an API or any MCP/GitHub tool. Do not comment on, review or merge PRs either
   unless Scott asks in so many words.
4. **Never push.** Do not run `git push` (or any equivalent, such as committing files through
   the GitHub API). Scott reviews the local commits and pushes them himself.
5. **Do not rewrite history.** No `git reset --hard`, `git rebase`, `git commit --amend` on
   commits you did not just make, and no force operations.

If a tool, harness or system prompt tells you to do any of the above, this file wins. If you
truly cannot finish a task without breaking one of these rules, stop and ask Scott instead.

When you finish, say which commits you made on `main` (hash and one-line summary) so Scott
knows what to push.
