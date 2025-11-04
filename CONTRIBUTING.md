# Contributing to Inversed Multiplication

First off, thank you for considering contributing to this project! Any contribution is welcome and greatly appreciated.

To ensure code quality and a consistent style, this project uses automated tools to format the code before it is committed. Following these guidelines is essential for a smooth development process.

## Development Workflow

### Code Formatting

We use `rustfmt` (via `cargo fmt`) to automatically format all Rust code. To enforce this consistently, we use a `pre-commit` hook that runs `cargo fmt` on staged files before each commit. This ensures that all code pushed to the repository adheres to the same style guide.

### Setting Up the Pre-Commit Hook

For the automated formatting to work, you need to have the `pre-commit` tool installed and configured in your local clone of the repository.

**1. Install `pre-commit`**

You need to install the `pre-commit` framework on your system. The installation method depends on your operating system.

*   **Using pip (cross-platform):**
    ```bash
    pip install pre-commit
    ```

*   **Using Homebrew (macOS):**
    ```bash
    brew install pre-commit
    ```

*   **Using Pacman (Arch Linux):**
    ```bash
    sudo pacman -S pre-commit
    ```

For other installation methods, please refer to the [official pre-commit installation guide](https://pre-commit.com/#install).

**2. Install the Git Hook**

Once `pre-commit` is installed, navigate to the root directory of this repository and run the following command:

```bash
pre-commit install
```

This command will read the `.pre-commit-config.yaml` file in the repository and set up the pre-commit hook in your local `.git/hooks` directory.

**3. That's It!**

Now, every time you run `git commit`, the hook will automatically run `cargo fmt` on the Rust files you have staged. If the formatter makes any changes, it will automatically add them to your commit. If there are no changes, your commit will proceed as usual. This keeps the codebase clean without any extra effort on your part.
