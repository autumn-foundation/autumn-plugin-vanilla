//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

use std::path::Path;

use smop::prelude::*;

/// Paths that must not be in the crate package.
const NOT_PACKAGED: &[&str] = &[
    "js-tests/",
    "node_modules/",
    ".github/",
    "docs/",
    "xtask/",
    "CLAUDE.md",
    "package.json",
];

/// Checks that the crate package has no test or tool files.
fn package_contents(root: &Path) -> Result<()> {
    let files = sh::cargo()
        .args(["package", "--list", "--locked"])
        .dir(root)
        .echo()
        .output()?;
    for path in NOT_PACKAGED {
        ensure!(
            !files.lines().any(|file| file.starts_with(path)),
            "{path} must not be in the package"
        );
    }
    Ok(())
}

/// The CI gate job: fails when a required job did not pass. CI sets
/// `RESULTS` (the job results) and `NOT_PASSED`.
fn ci_gate(_root: &Path) -> Result<()> {
    let results = std::env::var("RESULTS").unwrap_or_default();
    println!("results: {results}");
    ensure!(
        std::env::var("NOT_PASSED").as_deref() != Ok("true"),
        "a required job did not pass"
    );
    Ok(())
}

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target (pedantic + nursery) with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &["doc", "--locked", "--no-deps"],
        )],
    },
    Task {
        name: "js-syntax",
        about: "Check the syntax of the runtime and the demo script.",
        steps: &[
            Step::Cmd("node", &["--check", "assets/vanilla.js"]),
            Step::Cmd("node", &["--check", "static/js/app.js"]),
        ],
    },
    Task {
        name: "test",
        about: "Run each test: unit, integration, property and doc tests.",
        steps: &[Step::Cargo(&["test", "--locked"])],
    },
    Task {
        name: "msrv",
        about: "Check the library on the MSRV toolchain (1.97).",
        steps: &[Step::Toolchain("1.97", &["check", "--locked", "--lib"])],
    },
    Task {
        name: "coverage",
        about: "Run each target with coverage. Fail under 85% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--all-targets",
            "--fail-under-lines",
            "85",
        ])],
    },
    Task {
        name: "package",
        about: "Run a publish dry run and check the package file list.",
        steps: &[
            Step::Cargo(&["publish", "--locked", "--dry-run"]),
            Step::Run("package-contents", package_contents),
        ],
    },
    Task {
        name: "browser-setup",
        about: "Install the npm packages and Playwright Chromium (with system packages).",
        steps: &[
            Step::Cmd("npm", &["ci"]),
            Step::Cmd("npx", &["playwright", "install", "--with-deps", "chromium"]),
        ],
    },
    Task {
        name: "browser",
        about: "Run the browser tests: strict CSP, fake clock. Run browser-setup first.",
        steps: &[Step::Cmd("npm", &["test"])],
    },
    Task {
        name: "e2e",
        about: "Build the demo and run the end-to-end tests: real server, htmx, default CSP, SRI.",
        steps: &[
            Step::Cargo(&["build", "--locked", "--example", "vanilla_demo"]),
            Step::Cmd("npm", &["run", "test:e2e"]),
        ],
    },
    Task {
        name: "ci-gate",
        about: "CI only: fail when a required job did not pass (RESULTS, NOT_PASSED).",
        steps: &[Step::Run("ci-gate", ci_gate)],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "doc",
    "js-syntax",
    "test",
    "msrv",
    "coverage",
    "package",
    "browser-setup",
    "browser",
    "e2e",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["pre-commit"];
