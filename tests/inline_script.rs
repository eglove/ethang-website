//! The script guard: inline only, one page, no network.
//!
//! The site used to carry no JavaScript at all. It now carries one script, on
//! one page, and this file holds that line: nothing is fetched from another
//! origin, nothing is published as a `.js` file, and the script that is inlined
//! cannot send what it reads.

use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn dist() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("dist")
}

fn html_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk(&dist(), &mut files);
    files
        .into_iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("html"))
        .collect()
}

#[test]
fn no_page_loads_a_script_from_another_origin() {
    for file in html_files() {
        let html = std::fs::read_to_string(&file).unwrap();
        assert!(
            !html.contains("<script src"),
            "{} loads an external script",
            file.display()
        );
        assert!(
            !html.contains("<script type=\"module\""),
            "{} loads a module script",
            file.display()
        );
    }
}

#[test]
fn only_the_fingerprint_post_carries_a_script() {
    let root = dist();
    let mut with_script: Vec<String> = Vec::new();
    for file in html_files() {
        let html = std::fs::read_to_string(&file).unwrap();
        if html.contains("<script") {
            let relative = file
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            with_script.push(relative);
        }
    }
    with_script.sort();
    assert_eq!(
        with_script,
        vec!["blog/what-was-already-open/index.html".to_string()],
        "a page other than the fingerprint post carries a script"
    );
}

#[test]
fn the_script_source_is_never_published_as_a_file() {
    let mut files = Vec::new();
    walk(&dist(), &mut files);
    let published: Vec<String> = files
        .iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("js"))
        .map(|p| p.display().to_string())
        .collect();
    assert!(
        published.is_empty(),
        "JavaScript was published as a file: {published:#?}"
    );
}

#[test]
fn the_inlined_script_cannot_send_what_it_reads() {
    let page = dist().join("blog").join("what-was-already-open").join("index.html");
    let html = std::fs::read_to_string(&page).unwrap();
    let start = html.find("<script>").expect("the post carries no script");
    let end = html[start..].find("</script>").expect("the script is never closed") + start;
    let script = &html[start..end];
    for forbidden in [
        "fetch(",
        "XMLHttpRequest",
        "sendBeacon",
        "WebSocket",
        "EventSource",
        "import(",
        "new Image",
        "src=",
        "href=",
        "<a ",
        "postMessage",
    ] {
        assert!(
            !script.contains(forbidden),
            "the inlined script contains `{forbidden}`"
        );
    }
}
