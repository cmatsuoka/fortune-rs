# AGENTS.md

**Do not commit this file. It is for local use only.**

## Development resources

The following resources can be checked if the expected behavior is not clear:

- The reference implementation is /usr/games/fortune .
- The reference implementation's man page.

## Commits

- Never commit changes unless explicitly asked
- Use conventional commit style
- Create additional commits; never amend or force-push existing commits
- Write the description in textual prose, not as a list of bullet points
- State the problem being fixed and how it was fixed, without excessive detail
- Don't commit plan files or any .txt file in the project's root directory

## Commit author

All commits should be authored as:

```
Name: Stormclanker
Email: 288022783+stormclanker@users.noreply.github.com
```

Both the author and committer fields must use this identity.

## Branching

Always create commits on a feature or fix branch. Never commit directly to the main branch. Always create branches from main, never from another branch created to address an issue.

## Pushing commits

- Never push a commit unless explicitly asked
- Commits should be pushed to a branch in your fork, not to the upstream reposutory. Never push directly to main.

## Linting

Before committing, always run `cargo clippy -- -D warnings` to catch lint issues. The CI workflow will fail if clippy reports any warnings.

## Code comments

Do not use non-ASCII characters in code comments. Use only ASCII characters (letters, digits, basic punctuation) to ensure compatibility across tools and environments.

## Addressing GitHub review feedback

When addressing reviewer feedback on a PR already opened in GitHub:

- Create one commit per issue addressed

## Creating pull requests

Pull requests should be created in the upstream repository. Use the github-cli skill.

## Creating GitHub issues

Issues should be created in the upstream repository. Use the github-cli skill.
