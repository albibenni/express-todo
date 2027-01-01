use express_todo::instance::{Instance, acquire, dismiss};
use std::io::Read;

#[test]
fn second_invocation_signals_first_and_stale_instances_can_restart() {
    let dir = tempfile::tempdir().unwrap();
    let primary = match acquire(dir.path()).unwrap() {
        Instance::Primary(primary) => primary,
        Instance::Secondary => panic!("first invocation must own the socket"),
    };
    assert!(matches!(acquire(dir.path()).unwrap(), Instance::Secondary));
    let (mut stream, _) = primary.listener.accept().unwrap();
    let mut command = [0];
    stream.read_exact(&mut command).unwrap();
    assert_eq!(command, *b"T");
    drop(primary);
    assert!(matches!(acquire(dir.path()).unwrap(), Instance::Primary(_)));
}

#[test]
fn outside_click_dismissal_only_contacts_an_existing_instance() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!dismiss(&dir.path().join("missing")).unwrap());
    assert!(!dir.path().join("missing").exists());
    let primary = match acquire(dir.path()).unwrap() {
        Instance::Primary(primary) => primary,
        Instance::Secondary => panic!("expected a new instance"),
    };
    assert!(dismiss(dir.path()).unwrap());
    let (mut stream, _) = primary.listener.accept().unwrap();
    let mut command = [0];
    stream.read_exact(&mut command).unwrap();
    assert_eq!(command, *b"D");
}
