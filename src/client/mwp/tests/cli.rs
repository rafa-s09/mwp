//! Runs the built executable against a new project in a temporary folder.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs, process};

fn mwp(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mwp"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .trim()
        .to_string()
}

fn empty_dir(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("mwp-test-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn init_fills_the_project_and_keeps_existing_files() {
    let dir = empty_dir("init");
    fs::write(dir.join("AGENTS.md"), "mine").unwrap();
    stdout(&mwp(&dir, &["init", "--name", r#"My "shop""#]));

    assert_eq!(fs::read_to_string(dir.join("AGENTS.md")).unwrap(), "mine");
    let manifest = fs::read_to_string(dir.join("mwp/PROJECT.manifest")).unwrap();
    assert!(
        manifest.contains(r#""project": "My \"shop\"""#),
        "{manifest}"
    );
    assert!(
        !manifest.contains("YYYY") && !manifest.contains("Repository URL"),
        "{manifest}"
    );
    assert!(
        fs::read_to_string(dir.join("mwp/PROJECT.md"))
            .unwrap()
            .contains("# My \"shop\"")
    );
    let template = fs::read_to_string(dir.join("mwp/tasks/open/_template-task.md")).unwrap();
    assert!(template.contains("{{YYYY-MM-DD}}"));

    assert!(
        !mwp(&dir, &["init"]).status.success(),
        "a second init must fail"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn next_and_task_new_work_from_a_subfolder() {
    let dir = empty_dir("task");
    assert!(
        !mwp(&dir, &["next", "Task"]).status.success(),
        "no project yet"
    );
    stdout(&mwp(&dir, &["init"]));
    let sub = dir.join("src/deep");
    fs::create_dir_all(&sub).unwrap();

    let id = stdout(&mwp(&sub, &["next", "adr"]));
    assert!(
        id.starts_with("ADR-") && id.len() == "ADR-261215-k7m3".len(),
        "{id}"
    );
    assert!(!mwp(&sub, &["next", "FR"]).status.success());

    for (size, short) in [("XS", true), ("s", true), ("M", false), ("xl", false)] {
        let path = stdout(&mwp(
            &sub,
            &["task", "new", "Total do pedido", "--size", size],
        ));
        assert!(path.ends_with("-total-do-pedido.md"), "{path}");
        let task = fs::read_to_string(&path).unwrap();
        assert!(
            task.contains(&format!("\nsize: {} ", size.to_uppercase())),
            "{task}"
        );
        assert!(
            !task.contains("{{Task-") && !task.contains("{{Title}}"),
            "{task}"
        );
        assert_eq!(task.contains("## Plan"), !short);
        let file = Path::new(&path).file_name().unwrap().to_str().unwrap();
        assert!(
            task.contains(&format!("id: \"{}\"", &file[.."Task-261215-k7m3".len()])),
            "{task}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

const MODULE: &str = "---
kind: module
id: orders
type: domain
summary: Prices | totals
code: [src/**]
tests: []
specs: []
depends_on: []
updated: 2026-12-15
---

# Orders

## Functional rules
- **FR-01** Total is the sum.

## Tests
| ID | Covers | Scenario | File |
|---|---|---|---|
| TEST-261215-aaaa | FR-01 | sum | `src/a` |
";

/// A finished size S task; tests break one thing at a time.
const DONE: &str = "---
kind: task
id: Task-261215-dddd
status: done
size: S
modules: [orders]
---

# Task-261215-dddd — Fix

## Goal
Fix.

## Acceptance criteria
- [x] AC-1 [manual] Works.

## Closure
- **Done:** fixed
- **Acceptance evidence:**
  - AC-1: checked by hand
- **Notes:** none
";

fn adr(id: &str, status: &str, modules: &str) -> String {
    format!(
        "---\nkind: adr\nid: {id}\nstatus: {status}\ndate: 2026-12-15\nmodules: {modules}\nsupersedes: []\n---\n\n# {id} — Choice\n"
    )
}

/// A project with the `orders` module and an updated map.
fn project(name: &str) -> PathBuf {
    let dir = empty_dir(name);
    stdout(&mwp(&dir, &["init"]));
    fs::create_dir(dir.join("src")).unwrap();
    fs::write(dir.join("mwp/modules/orders.md"), MODULE).unwrap();
    stdout(&mwp(&dir, &["map", "--write"]));
    dir
}

#[test]
fn map_writes_the_table_and_detects_changes() {
    let dir = empty_dir("map");
    stdout(&mwp(&dir, &["init"]));
    stdout(&mwp(&dir, &["map", "--check"]));
    fs::write(dir.join("mwp/modules/orders.md"), MODULE).unwrap();
    assert!(!mwp(&dir, &["map", "--check"]).status.success());
    stdout(&mwp(&dir, &["map", "--write"]));
    stdout(&mwp(&dir, &["map", "--check"]));
    let map = fs::read_to_string(dir.join("mwp/map.md")).unwrap();
    assert!(
        map.contains("| orders | domain | Prices \\| totals | `src/**` | — | — |"),
        "{map}"
    );
    assert!(
        map.contains("# Module map"),
        "text outside the markers stays"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn context_lists_cited_related_and_missing_documents() {
    let dir = project("context");
    for (id, status, modules) in [
        ("ADR-261215-aaaa", "accepted", "[]"),
        ("ADR-261215-bbbb", "accepted", "[orders]"),
        ("ADR-261215-cccc", "accepted", "[other]"),
        ("ADR-261215-dddd", "proposed", "[]"),
    ] {
        let path = dir.join(format!("mwp/decisions/{id}.md"));
        fs::write(path, adr(id, status, modules)).unwrap();
    }
    let task = DONE
        .replace("status: done", "status: open")
        .replace("[orders]", "[orders, ghost]");
    fs::write(dir.join("mwp/tasks/open/Task-261215-dddd-fix.md"), task).unwrap();

    let text = stdout(&mwp(&dir, &["context", "Task-261215-dddd"]));
    assert!(text.contains("mwp/modules/orders.md"), "{text}");
    assert!(
        text.contains("ADR-261215-aaaa.md") && text.contains("ADR-261215-bbbb.md"),
        "{text}"
    );
    assert!(
        !text.contains("ADR-261215-cccc") && !text.contains("ADR-261215-dddd"),
        "{text}"
    );
    assert!(
        text.contains("MISSING") && text.contains("ghost (in modules:)"),
        "{text}"
    );
    let json = stdout(&mwp(&dir, &["context", "Task-261215-dddd", "--json"]));
    assert!(json.contains("\"read_if_touched\""), "{json}");
    assert!(!mwp(&dir, &["context", "Task-261215-zzzz"]).status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lint_accepts_a_good_project_and_names_each_problem() {
    let dir = project("lint");
    let done = dir.join("mwp/tasks/done/Task-261215-dddd-fix.md");
    fs::write(&done, DONE).unwrap();
    stdout(&mwp(&dir, &["lint"]));

    for (from, to, expected) in [
        ("id: Task-261215-dddd", "id: T-0001", "invalid `id`"),
        (
            "id: Task-261215-dddd",
            "id: Task-261215-eeee",
            "file name does not match",
        ),
        ("size: S", "size: XXL", "`size` must be one of"),
        ("size: S", "size: L", "needs `plan_approved`"),
        (
            "modules: [orders]",
            "modules: orders",
            "`modules` must be a list",
        ),
        ("status: done", "status: open", "belongs in tasks/open/"),
        ("- [x] AC-1", "- [ ] AC-1", "AC-1 is not met"),
        (
            "  - AC-1: checked",
            "  - AC-10: checked",
            "AC-1 has no line",
        ),
        (
            "**Done:** fixed",
            "**Done:** <!-- hint -->",
            "`Done` is empty",
        ),
        ("kind: task", "kind: [task", "invalid front matter"),
    ] {
        fs::write(&done, DONE.replace(from, to)).unwrap();
        let output = mwp(&dir, &["lint"]);
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            !output.status.success() && text.contains(expected),
            "{expected}:\n{text}"
        );
    }

    fs::remove_file(&done).unwrap();
    for id in ["Task-261215-aaaa", "Task-261215-bbbb"] {
        let task = DONE
            .replace("Task-261215-dddd", id)
            .replace("status: done", "status: in_progress");
        fs::write(dir.join(format!("mwp/tasks/open/{id}.md")), task).unwrap();
    }
    let output = mwp(&dir, &["lint", "--json"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        !output.status.success() && text.contains("module orders is also held by"),
        "{text}"
    );
    fs::remove_dir_all(dir).unwrap();
}

fn stderr(output: &Output) -> String {
    assert!(!output.status.success(), "must fail");
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_task_goes_through_its_states_and_holds_its_modules() {
    let dir = project("states");
    let open = |id: &str| dir.join(format!("mwp/tasks/open/{id}.md"));
    let (a, b) = ("Task-261215-aaaa", "Task-261215-bbbb");
    for id in [a, b] {
        let task = DONE
            .replace("Task-261215-dddd", id)
            .replace("status: done", "status: open");
        fs::write(open(id), task).unwrap();
    }
    let text = fs::read_to_string(open(b)).unwrap();
    fs::write(
        open(b),
        text.replace("size: S", &format!("size: S\ndepends_on: [{a}]")),
    )
    .unwrap();

    assert!(stderr(&mwp(&dir, &["task", "start", b])).contains("it depends on Task-261215-aaaa"));
    assert!(stderr(&mwp(&dir, &["task", "close", a])).contains("is open"));
    stdout(&mwp(&dir, &["task", "start", a]));
    assert!(stderr(&mwp(&dir, &["task", "start", a])).contains("is in_progress"));
    assert!(stderr(&mwp(&dir, &["task", "start", b])).contains("module orders is held by"));
    assert!(stdout(&mwp(&dir, &["locks"])).contains("orders  Task-261215-aaaa (in_progress)"));

    stdout(&mwp(
        &dir,
        &["task", "block", a, r#"needs "key" #42: \ now"#],
    ));
    let blocked = fs::read_to_string(open(a)).unwrap();
    assert!(
        blocked.contains(r#"blocked_reason: "needs \"key\" #42: \\ now""#),
        "{blocked}"
    );
    assert_eq!(stdout(&mwp(&dir, &["locks"])), "no module is held");
    stdout(&mwp(&dir, &["lint"]));

    stdout(&mwp(&dir, &["task", "start", a]));
    assert!(
        fs::read_to_string(open(a))
            .unwrap()
            .contains("\nblocked_reason:\n")
    );
    stdout(&mwp(&dir, &["task", "review", a]));
    assert!(stdout(&mwp(&dir, &["locks", "--json"])).contains("\"review\""));

    let good = fs::read_to_string(open(a)).unwrap();
    fs::write(open(a), good.replace("- [x] AC-1", "- [ ] AC-1")).unwrap();
    assert!(stderr(&mwp(&dir, &["task", "close", a])).contains("AC-1 is not met"));
    assert!(open(a).exists(), "a refused close changes nothing");
    fs::write(open(a), good).unwrap();
    stdout(&mwp(&dir, &["task", "close", a]));
    assert!(!open(a).exists());
    let closed = fs::read_to_string(dir.join(format!("mwp/tasks/done/{a}.md"))).unwrap();
    assert!(closed.contains("status: done"), "{closed}");
    assert!(stderr(&mwp(&dir, &["task", "start", a])).contains("is closed and never changes"));

    stdout(&mwp(&dir, &["task", "start", b]));
    let failed = fs::read_to_string(open(b)).unwrap();
    let failed = failed.replace("- [x] AC-1", "- [-] AC-1");
    fs::write(open(b), &failed).unwrap();
    assert!(
        stderr(&mwp(&dir, &["task", "close", b, "--replanned"])).contains("`Replanning` is empty")
    );
    fs::write(open(b), failed + "- **Replanning:** the API is gone\n").unwrap();
    stdout(&mwp(&dir, &["task", "close", b, "--replanned"]));
    stdout(&mwp(&dir, &["lint"]));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn only_one_of_many_agents_gets_the_module() {
    let dir = project("race");
    let ids: Vec<String> = (2..8).map(|n| format!("Task-261215-aaa{n}")).collect();
    for id in &ids {
        let task = DONE
            .replace("Task-261215-dddd", id)
            .replace("status: done", "status: open");
        fs::write(dir.join(format!("mwp/tasks/open/{id}.md")), task).unwrap();
    }
    let started = std::thread::scope(|scope| {
        let agents: Vec<_> = ids
            .iter()
            .map(|id| scope.spawn(|| mwp(&dir, &["task", "start", id]).status.success()))
            .collect();
        agents
            .into_iter()
            .map(|agent| agent.join().unwrap())
            .filter(|ok| *ok)
            .count()
    });
    assert_eq!(started, 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn init_installs_the_skill_where_each_agent_looks() {
    let (claude, others) = (".claude/skills/mwp/SKILL.md", ".agents/skills/mwp/SKILL.md");
    for (agents, expected) in [
        (None, [true, true]),
        (Some("claude"), [true, false]),
        (Some("codex,Cursor,copilot,other"), [false, true]),
        (Some("claude,codex"), [true, true]),
    ] {
        let dir = empty_dir("agents");
        let mut args = vec!["init"];
        args.extend(agents.iter().flat_map(|agents| ["--agent", agents]));
        stdout(&mwp(&dir, &args));
        let installed = [claude, others].map(|file| dir.join(file).exists());
        assert_eq!(installed, expected, "{agents:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    let dir = empty_dir("agents");
    assert!(!mwp(&dir, &["init", "--agent", "unknown"]).status.success());
    fs::create_dir_all(dir.join(".claude/skills/mwp")).unwrap();
    fs::write(dir.join(claude), "mine").unwrap();
    fs::write(dir.join("CLAUDE.md"), "# Rules").unwrap();
    fs::write(dir.join("GEMINI.md"), "@./AGENTS.md").unwrap();
    let text = stdout(&mwp(&dir, &["init"]));
    assert_eq!(fs::read_to_string(dir.join(claude)).unwrap(), "mine");
    assert!(
        text.contains("- CLAUDE.md may keep") && !text.contains("- GEMINI.md"),
        "{text}"
    );
    let skill = fs::read_to_string(dir.join(others)).unwrap();
    assert!(
        skill.contains("{{placeholder}}"),
        "skills are copied as they are"
    );
    fs::remove_dir_all(dir).unwrap();
}
