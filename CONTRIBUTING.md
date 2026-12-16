# Contributing

Thank you for considering contributing to this project!

## Code of Conduct

By participating, you agree to uphold a respectful and inclusive environment.

## How to Contribute

### Reporting Bugs

Before submitting a bug report:

- Check the [issue tracker](../../issues) to see if it has already been reported.
- Collect information: OS, version, steps to reproduce, expected vs actual behavior.

Open an issue using the **Bug Report** template.

### Suggesting Features

Open an issue using the **Feature Request** template and describe:

- The problem you're trying to solve.
- Your proposed solution.
- Alternatives you've considered.

### Submitting Pull Requests

1. **Fork** the repository and create your branch from `main` (or `master`).
2. **Name your branch** following the convention: `type/short-description`
   - `feat/add-login` — new feature
   - `fix/null-pointer` — bug fix
   - `docs/update-readme` — documentation only
   - `chore/update-deps` — maintenance
3. **Write tests** for your changes where applicable.
4. **Ensure** all existing tests and linters pass.
5. **Commit** using [Conventional Commits](https://www.conventionalcommits.org/):

   ```
   feat: add user authentication
   fix: resolve nil pointer in parser
   docs: update installation guide
   ```

6. **Open a Pull Request** against the `main` branch using the PR template.

## Development Setup

```sh
# 1. Clone your fork
git clone https://github.com/<your-username>/<repo>.git
cd <repo>

# 2. Install dependencies
# [ADD STACK-SPECIFIC INSTRUCTIONS HERE]

# 3. Copy environment variables
cp .env.example .env

# 4. Run tests
# [ADD STACK-SPECIFIC TEST COMMAND HERE]
```

## Coding Standards

- All code, identifiers, comments, and documentation must be in **English**.
- Follow the existing code style and formatting.
- Keep commits atomic and focused on a single concern.
- Update relevant documentation alongside code changes.

## Review Process

- A maintainer will review your PR within a reasonable timeframe.
- Address review feedback by pushing new commits (do not force-push during review).
- Once approved, a maintainer will merge the PR.

## License

By contributing, you agree that your contributions will be licensed under the same license as this project. See [LICENSE](LICENSE) for details.
