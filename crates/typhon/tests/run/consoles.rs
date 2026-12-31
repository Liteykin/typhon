//! Compares programs at a console of Windows, where somebody types while they wait.

use super::*;

#[test]
fn keys_match_python() {
    each(files("tests/console"), |file| {
        let outcome = |name: &str, command: &mut Command| {
            let out = Temporary::of(name, file);
            command.arg(&out.0);
            let mut driver = python();
            driver.arg("tests/support/console.py").arg(file.with_extension("in")).arg(&out.0);
            let driven = run(driver.arg(command.get_program()).args(command.get_args()));
            assert_eq!(driven.err, "", "{}", file.display());
            (std::fs::read_to_string(&out.0).expect("the program writes it"), driven.code)
        };
        let theirs = outcome("python", python().arg(file));
        assert_eq!(outcome("run", typhon().arg("run").arg(file)), theirs, "{}", file.display());
    });
}
