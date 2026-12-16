use std::fs;
use std::process::Command;

const MANIFEST: &str = "wirelace.toml";
use wirelace_testing::Fixture;

fn driver(fixture: &Fixture) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wirelace"));
    command.current_dir(fixture.path());
    command
}

#[test]
fn style_prints_rules_and_a_config_without_reading_the_manifest() {
    let fixture = Fixture::new("standalone-fmt-style");
    fixture.file(MANIFEST, "invalid TOML");
    let output = driver(&fixture).arg("--style").output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for rule in [
        "lowRISC",
        "Named connections align",
        "Leading commas",
        "Trailing port commas",
        "2 × max-pad",
        ",.awvalid_i",
        "Each packed dimension",
        "Inline assignments in an `if` / `else if` chain",
        "(* wirelace_skip *)",
        "## Expressions",
        "// > Heading",
        "(* wirelace_regions *)",
    ] {
        assert!(text.contains(rule), "style omits {rule:?}");
    }
    assert!(!text.contains("## Design"));
    assert!(!text.contains("comment-regions"));
}

#[test]
fn init_creates_a_config_that_formats_comment_regions() {
    let fixture = Fixture::new("standalone-fmt-init");
    let output = driver(&fixture).arg("--init").output().unwrap();
    assert!(output.status.success());
    let config = fs::read_to_string(fixture.path().join(MANIFEST)).unwrap();
    assert!(config.starts_with("[fmt]\n"));
    assert!(!config.contains("comment-regions"));

    let file = fixture.file(
        "top.sv",
        "module top;\n// > Signals\nlogic ready;\nendmodule\n",
    );
    let output = driver(&fixture).arg("top.sv").output().unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        "module top;\n  // > Signals\n    logic ready;\nendmodule\n"
    );
}

#[test]
fn init_preserves_an_existing_manifest() {
    let fixture = Fixture::new("standalone-fmt-preserve-manifest");
    let existing = "[package]\nname = \"example\"\n";
    let path = fixture.file(MANIFEST, existing);
    let output = driver(&fixture).arg("--init").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains(MANIFEST));
    assert_eq!(fs::read_to_string(path).unwrap(), existing);
}

#[test]
fn style_and_init_are_exclusive() {
    let fixture = Fixture::new("standalone-fmt-exclusive-options");
    for args in [
        ["--init", "--style"],
        ["--init", "top.sv"],
        ["--style", "--check"],
    ] {
        let output = driver(&fixture).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "arguments {args:?}");
    }
    assert!(!fixture.path().join(MANIFEST).exists());
}

#[test]
fn discovery_honors_ignores_exclusions_and_parent_config() {
    let dir = Fixture::new("discovery");
    dir.file(
        MANIFEST,
        "[fmt]\nindent=4\nexclude=['rtl/vendor', 'rtl/raw.sv']",
    );
    dir.file(".gitignore", "rtl/ignored.sv\n");
    let source = "module m;logic x;endmodule\n";
    let paths = ["vendor/x.sv", "raw.sv", "ignored.sv", "keep.txt"]
        .map(|name| dir.file(&format!("rtl/{name}"), source));
    let rtl = dir.file("rtl/top.sv", source);
    let header = dir.file("defs.svh", "  // header\n");
    let output = driver(&dir)
        .current_dir(dir.path().join("rtl"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(rtl).unwrap(),
        "module m;\n    logic x;\nendmodule\n"
    );
    assert_eq!(fs::read_to_string(header).unwrap(), "// header\n");
    for path in paths {
        assert_eq!(fs::read_to_string(path).unwrap(), source);
    }
}

#[test]
fn lists_and_directories_share_a_deterministic_queue() {
    let dir = Fixture::new("lists");
    dir.file("lists/main.f", "-F lists/nested.f\nrtl/a.sv\n");
    dir.file(
        "lists/nested.f",
        "+define+TEST +incdir+../rtl\n../rtl/b.v\n",
    );
    let source = "module m; endmodule";
    let file = dir.file("rtl/a.sv", source);
    dir.file("rtl/b.v", source);
    let args = ["--check", "-f", "lists/main.f", "rtl", "-j"];
    let check = driver(&dir).args(args).arg("2").output().unwrap();
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&check.stdout).lines().count(), 2);
    assert_eq!(
        check.stdout,
        driver(&dir).args(args).arg("1").output().unwrap().stdout
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), source);
    assert!(
        driver(&dir)
            .args(["-F", "lists/nested.f"])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(fs::read_to_string(file).unwrap(), source);
}

#[test]
fn invalid_inputs_never_modify_the_named_file() {
    let dir = Fixture::new("invalid");
    let file = dir.file("top.sv", "module m; endmodule");
    dir.file("bad.toml", "[fmt]\ncomment-regions=true\n");
    dir.file("cycle.f", "-F cycle.f\n");
    for args in [
        vec!["top.sv", "-"],
        vec!["top.sv", "-F", "cycle.f"],
        vec!["top.sv", "--config", "bad.toml"],
        vec!["top.sv", "--diff", "--check"],
    ] {
        assert!(!driver(&dir).args(args).output().unwrap().status.success());
        assert_eq!(fs::read_to_string(&file).unwrap(), "module m; endmodule");
    }
}

#[test]
fn full_template_is_opt_in_and_cannot_overwrite_a_file() {
    let dir = Fixture::new("full-init");
    for args in [
        vec!["--full"],
        vec!["--init", "--full", "m.sv"],
        vec!["--full", "--init", "-f", "list.f"],
        vec!["--init", "--full", "--jobs", "1"],
    ] {
        assert_eq!(
            driver(&dir).args(args).output().unwrap().status.code(),
            Some(2)
        );
    }
    assert!(
        driver(&dir)
            .args(["--init", "--full"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let file = dir.path().join(MANIFEST);
    let config = fs::read_to_string(&file).unwrap();
    assert!(config.contains("ternary-alignment = \"none\""));
    assert!(config.contains("# max-pad = 32"));
    assert!(
        !driver(&dir)
            .args(["--full", "--init"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), config);
    let style = driver(&dir).arg("--style").output().unwrap();
    assert!(String::from_utf8(style.stdout).unwrap().contains(&config));
}

#[test]
fn typed_options_apply_and_bad_settings_leave_inputs_alone() {
    let dir = Fixture::new("formatting-options");
    let file = dir.file("m.sv", "module m; assign x={a,\nb}; endmodule");
    let manifest = dir.file(MANIFEST, "[fmt]\nlists.concat-layout='preserve'\n");
    assert!(driver(&dir).arg("m.sv").output().unwrap().status.success());
    let before = fs::read_to_string(&file).unwrap();
    assert!(before.contains("{a,\n"));
    for entry in [
        "instances.commas='left'",
        "lists.align-pattern-commas=1",
        "expressions.max-pad=-1",
        "case_alignment='body'",
        "infer-regions=true",
        "profile='unlisted'",
        "profile=0",
        "profile='compact'\nunknown-option=true",
        "profile='wirelace'\ninstances.commas='left'",
    ] {
        fs::write(&manifest, format!("[fmt]\n{entry}\n")).unwrap();
        let result = driver(&dir).arg("m.sv").output().unwrap();
        assert!(!result.status.success(), "{entry}");
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }
}

#[test]
fn profiles_apply_before_explicit_fields_in_any_order() {
    let dir = Fixture::new("profiles");
    let file = dir.file("m.sv", "module m; assign x={a,\nb}; endmodule");
    let manifest = dir.file(MANIFEST, "[fmt]\nprofile='preserve'\n");
    let run = || {
        let output = driver(&dir).arg("m.sv").output().unwrap();
        assert!(output.status.success(), "{:?}", output.stderr);
        fs::read_to_string(&file).unwrap()
    };
    assert!(run().contains("{a,\n"));
    fs::write(
        &manifest,
        "[fmt]\nlists.concat-layout='compact'\nprofile='preserve'\n",
    )
    .unwrap();
    assert!(run().contains("{a, b}"));
    fs::write(&file, "module m; logic a; logic data; endmodule").unwrap();
    fs::write(
        &manifest,
        "[fmt]\nprofile='lowrisc'\ndeclarations.align-semicolons=true\n",
    )
    .unwrap();
    assert!(run().contains("logic a    ;"));
    fs::write(&manifest, "[fmt]\nprofile='compact'\n").unwrap();
    assert!(run().contains("logic a;"));
    fs::write(
        &file,
        "module m #(parameter int N=1,parameter int M=42,parameter int L=2)(); endmodule",
    )
    .unwrap();
    fs::write(&manifest, "[fmt]\nprofile='wirelace'\n").unwrap();
    assert!(run().contains("N = 1  ,"));
    for key in [
        "declarations.align-parameter-commas=false",
        "expressions.max-pad=0",
    ] {
        fs::write(&manifest, format!("[fmt]\nprofile='wirelace'\n{key}\n")).unwrap();
        assert!(run().contains("N = 1,"));
    }
}

#[test]
fn path_rules_follow_the_config_and_preserve_explicit_fields() {
    let dir = Fixture::new("paths");
    dir.file(
        "src/custom.toml",
        r#"
[fmt]
profile = "wirelace"
indent = 3
exclude = ["rtl/generated"]
[[fmt.overrides]]
files = ["rtl", "other/*.v"]
profile = "compact"
indent = 4
declarations.align-semicolons = true
max-pad = 0
[[fmt.overrides]]
files = ["rtl/*.sv"]
indent = 6
[[fmt.overrides]]
files = ["rtl/top.sv"]
profile = "lowrisc"
max-pad = 10
"#,
    );
    let input = "module m;logic x;logic longer;endmodule";
    let paths = [
        "src/rtl/top.sv",
        "src/rtl/sub/x.sv",
        "src/rtl/generated/y.sv",
        "other.sv",
        "src/other/a.v",
    ]
    .map(|p| dir.file(p, input));
    dir.file("lists/nested.f", "../src/rtl/sub/x.sv\n../src/other/a.v\n");
    dir.file("top.f", "src/rtl/../rtl/top.sv\nother.sv\n");
    let run = |j: &str, mode: &str| {
        driver(&dir)
            .args([
                "--config",
                "src/custom.toml",
                "-F",
                "lists/nested.f",
                "-f",
                "top.f",
                "src/rtl",
                "-j",
                j,
                mode,
            ])
            .output()
            .unwrap()
    };
    let diff = run("1", "--diff");
    assert_eq!(diff.status.code(), Some(1), "{diff:?}");
    assert_eq!(diff.stdout, run("4", "--diff").stdout);
    assert_eq!(
        run("4", "--check")
            .stdout
            .split(|&b| b == b'\n')
            .filter(|l| !l.is_empty())
            .count(),
        4
    );
    for path in &paths {
        assert_eq!(fs::read_to_string(path).unwrap(), input);
    }
    assert!(
        driver(&dir)
            .args([
                "--config",
                "src/custom.toml",
                "-F",
                "lists/nested.f",
                "-f",
                "top.f",
                "src/rtl",
                "-j",
                "3"
            ])
            .status()
            .unwrap()
            .success()
    );
    let [top, sub, generated, other, v] = paths.map(|p| fs::read_to_string(p).unwrap());
    assert!(top.contains("\n      logic x      ;"), "{top}");
    assert!(sub.contains("\n    logic x;"), "{sub}");
    assert_eq!(sub, v);
    assert_eq!(generated, input);
    assert!(other.contains("\n   logic x      ;"), "{other}");
    assert!(run("1", "--check").status.success());
}

#[test]
fn stdin_filename_selects_settings_without_opening_a_file() {
    use std::io::Write;
    use std::process::Stdio;
    let dir = Fixture::new("stdin-path");
    dir.file(
        MANIFEST,
        "[fmt]\nexclude=['rtl/raw.sv']\n[[fmt.overrides]]\nfiles=['rtl/**']\nindent=4",
    );
    let run = |args: &[&str]| {
        let mut child = driver(&dir)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"module m;logic a;endmodule")
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let output = run(&["--stdin-filename", "rtl/a.sv", "-"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"module m;\n    logic a;\nendmodule\n");
    assert_eq!(run(&["-"]).stdout, b"module m;\n  logic a;\nendmodule\n");
    assert_eq!(
        run(&["--check", "--stdin-filename", "rtl/a.sv", "-"]).stdout,
        b"rtl/a.sv\n"
    );
    assert_eq!(
        run(&["--stdin-filename", "rtl/raw.sv", "-"]).stdout,
        b"module m;logic a;endmodule"
    );
    assert!(
        run(&["--stdin-filename", "rtl/raw.sv", "--check", "-"])
            .status
            .success()
    );
    assert!(!dir.path().join("rtl/a.sv").exists());
    assert!(
        !driver(&dir)
            .args(["--stdin-filename", "rtl/a.sv"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn invalid_unmatched_rules_stop_before_writing() {
    let dir = Fixture::new("invalid-rules");
    let path = dir.file(MANIFEST, "");
    let input = "module m;endmodule";
    let top = dir.file("m.sv", input);
    for fields in [
        "files=[]",
        "files=['']",
        "files=['[']",
        "files=['../file.sv']",
        "indent=3",
        "files=['missing']\nprofile='bad'",
        "files=['rtl/**']\nindent=-1",
        "files=['unused']\nexclude=[]",
        "files=['unused']\nunknown=true",
    ] {
        fs::write(&path, format!("[[fmt.overrides]]\n{fields}\n")).unwrap();
        let out = driver(&dir).arg("m.sv").output().unwrap();
        assert!(!out.status.success(), "{fields}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(MANIFEST));
        assert_eq!(fs::read_to_string(&top).unwrap(), input);
    }
}

#[test]
fn show_config_resolves_layers_and_round_trips_as_toml() {
    let dir = Fixture::new("effective-config");
    dir.file(
        "project/custom.toml",
        r#"
[fmt]
profile = "lowrisc"
width = 95
exclude = ["rtl/generated"]
[[fmt.overrides]]
files = ["rtl"]
profile = "wirelace"
indent = 4
[fmt.overrides.expressions]
align-operators = false
[[fmt.overrides]]
files = ["rtl/core.sv"]
width = 72
[fmt.overrides.instances]
close-max-pad = 0
"#,
    );
    let show = |config: &str, path: &str| {
        let out = driver(&dir)
            .args(["--show-config", path, "--config", config])
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    };
    let config = "project/custom.toml";
    let text = show(config, "project/rtl/./core.sv");
    let settings: toml::Table = toml::from_str(&text).unwrap();
    let fmt = &settings["fmt"];
    assert_eq!(fmt["profile"].as_str(), Some("wirelace"));
    assert_eq!(fmt["width"].as_integer(), Some(72));
    assert_eq!(fmt["indent"].as_integer(), Some(4));
    assert_eq!(fmt["expressions"]["max-pad"].as_integer(), Some(32));
    assert_eq!(fmt["expressions"]["align-operators"].as_bool(), Some(false));
    assert_eq!(fmt["instances"]["close-max-pad"].as_integer(), Some(0));
    assert_eq!(fmt["lists"]["concat-layout"].as_str(), Some("preserve"));
    assert!(fmt.get("overrides").is_none() && fmt.get("exclude").is_none());
    assert!(!dir.path().join("project/rtl/core.sv").exists());
    dir.file("snapshot.toml", &text);
    assert_eq!(text, show("snapshot.toml", "another.sv"));
    assert!(show(config, "project/rtl/generated/top.sv").starts_with("# This path is excluded"));
    assert!(show(config, "outside.sv").contains("profile = \"lowrisc\""));
}

#[test]
fn show_config_never_formats_inputs_or_creates_a_manifest() {
    let dir = Fixture::new("show-defaults");
    let file = dir.file("m.sv", "module m;endmodule");
    let output = driver(&dir)
        .args(["--show-config", "m.sv"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let table: toml::Table = toml::from_str(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
    let fmt = &table["fmt"];
    assert_eq!(fmt["expressions"]["max-pad"], fmt["max-pad"]);
    assert_eq!(fmt["lists"]["concat-layout"].as_str(), Some("compact"));
    assert!(fmt.get("profile").is_none());
    assert!(fmt["instances"].get("close-max-pad").is_none());
    for flags in [
        &["--init"][..],
        &["--check"],
        &["--diff"],
        &["--style"],
        &["-"],
        &["m.sv"],
        &["-f", "input.f"],
        &["--stdin-filename", "m.sv"],
    ] {
        let out = driver(&dir)
            .args(["--show-config", "m.sv"])
            .args(flags)
            .output()
            .unwrap();
        assert!(!out.status.success(), "{flags:?}");
    }
    assert_eq!(fs::read_to_string(file).unwrap(), "module m;endmodule");
    assert!(!dir.path().join(MANIFEST).exists());
}

#[test]
fn wirelace_keeps_explicit_concat_rows_but_still_wraps_long_lines() {
    let dir = Fixture::new("profile-concat");
    let file = dir.file(
        "m.sv",
        "module m;
assign x={a, b,
c};
assign y={a,b};
assign z={first_payload_word,second_payload_word,third_payload_word};
endmodule",
    );
    let config = dir.file(MANIFEST, "[fmt]\nprofile='wirelace'\nwidth=48\n");
    let run = || {
        let out = driver(&dir).arg("m.sv").output().unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        fs::read_to_string(&file).unwrap()
    };
    let text = run();
    assert!(
        text.contains("x = {a, b,\n") && text.contains("y = {a, b};"),
        "{text}"
    );
    assert!(text.lines().all(|l| l.len() <= 48), "{text}");
    assert_eq!(text, run());
    fs::write(
        config,
        "[fmt]\nprofile='wirelace'\n[fmt.lists]\nconcat-layout='compact'",
    )
    .unwrap();
    assert!(run().contains("x = {a, b, c};"));
}
