use php_om::{program::{execute_program, Mode, Fault}, vm::execute_vm};
use std::{io::Write, process::{Command, Stdio}};
const CASES: &[(&str,&str,&str)] = &[
    ("arithmetic", "<?php echo 2+3*4;", "14"),
    ("function", "<?php function twice($x){return $x*2;} echo twice(21);", "42"),
    ("float", "<?php echo 1.5+2.25;", "3.75"),
    ("boolean-null", "<?php echo true; echo false; echo null;", "1"),
    ("array", "<?php $a=[7,8,9]; echo $a[1];", "8"),
    ("branch", "<?php if (false) {echo 9;} else {echo 42;}", "42"),
    ("loop", "<?php $n=3; while ($n) {echo $n; $n=$n-1;}", "321"),
];
#[test] fn oracle_golden_and_vm_parity() {
    for (name,src,want) in CASES {
        assert_eq!(execute_program(src,Mode::PhpSubset).unwrap(),*want,"AST: {name}");
        assert_eq!(execute_vm(src,Mode::PhpSubset).unwrap(),*want,"VM: {name}");
    }
}
#[test] fn live_php_oracle() {
    if std::env::var("PHP_OM_ORACLE").as_deref() != Ok("1") {
        eprintln!("Live PHP comparison disabled; set PHP_OM_ORACLE=1");
        return;
    }
    let version = Command::new("php").args(["-n","-v"]).output().expect("PHP reference CLI required");
    assert!(version.status.success());
    eprintln!("{}",String::from_utf8_lossy(&version.stdout));
    for (name,src,want) in CASES {
        let mut child = Command::new("php").arg("-n").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(src.as_bytes()).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success() && result.stderr.is_empty(),"oracle: {name}");
        assert_eq!(result.stdout,want.as_bytes(),"oracle: {name}");
        assert_eq!(execute_program(src,Mode::PhpSubset).unwrap().as_bytes(),result.stdout,"AST: {name}");
        assert_eq!(execute_vm(src,Mode::PhpSubset).unwrap().as_bytes(),result.stdout,"VM: {name}");
    }
}
#[test] fn errors_and_fuel() {
    for (src,want) in [
        ("<?php echo [1][2];",Fault::Undefined),
        ("<?php echo [1];",Fault::Type),
        ("<?php while (true) {}",Fault::Limit),
        ("<?php function f(){return f();} echo f();",Fault::Limit),
        ("<?php echo 1.5+'x';",Fault::Type),
        ("<?php echo [1;",Fault::Syntax),
    ] {
        assert_eq!(execute_program(src,Mode::PhpSubset),Err(want.clone()),"AST {src}");
        assert_eq!(execute_vm(src,Mode::PhpSubset),Err(want),"VM {src}");
    }
}
#[test] fn native_vm() {
    let src="let n=3; while (n) {print [n][0]; let n=n-1;}";
    assert_eq!(execute_program(src,Mode::Omega).unwrap(),"321");
    assert_eq!(execute_vm(src,Mode::Omega).unwrap(),"321");
}
