use mca_sqlite_poc::{Error, Store};
use tempfile::tempdir;

#[tokio::test]
async fn migration_and_reopen() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("poc.sqlite");
    let store = Store::new(path.clone());
    store.migrate().await.unwrap();
    store.migrate().await.unwrap();
    store.save_profile("p1".into(), "Synthetic candidate".into()).await.unwrap();
    drop(store);
    let reopened = Store::new(path);
    assert_eq!(reopened.read_profile("p1".into()).await.unwrap().as_deref(), Some("Synthetic candidate"));
}

#[tokio::test]
async fn parameters_and_uniqueness() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().join("poc.sqlite"));
    store.migrate().await.unwrap();
    let name = "O'Neil; DROP TABLE profile; --";
    store.save_profile("p1".into(), name.into()).await.unwrap();
    assert_eq!(store.read_profile("p1".into()).await.unwrap().as_deref(), Some(name));
    assert!(store.save_profile("p1".into(), "duplicate".into()).await.is_err());
}

#[tokio::test]
async fn foreign_key_and_rollback() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("poc.sqlite");
    let store = Store::new(path.clone());
    store.migrate().await.unwrap();
    assert!(matches!(
        store.add_skill("missing".into(), "Rust".into()).await,
        Err(Error::Database(_))
    ));
    // Force a genuine database failure after the parent insert.
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER reject_test_skill BEFORE INSERT ON profile_skill
         WHEN NEW.skill = 'Rejected by database'
         BEGIN SELECT RAISE(ABORT, 'synthetic failure'); END;"
    ).unwrap();
    drop(conn);
    assert!(matches!(
        store.save_profile_with_skill("p1".into(), "Synthetic candidate".into(), "Rejected by database".into()).await,
        Err(Error::Database(_))
    ));
    assert_eq!(store.read_profile("p1".into()).await.unwrap(), None);
    store.save_profile_with_skill("p1".into(), "Synthetic candidate".into(), "Rust".into()).await.unwrap();
    assert!(matches!(
        store.add_skill("p1".into(), "Rust".into()).await,
        Err(Error::Database(_))
    ));
    let conn = rusqlite::Connection::open(&path).unwrap();
    let count: i64 = conn.query_row("SELECT count(*) FROM profile_skill", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn blank_skills_are_rejected_before_writing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("poc.sqlite");
    let store = Store::new(path.clone());
    store.migrate().await.unwrap();
    store.save_profile("existing".into(), "Synthetic candidate".into()).await.unwrap();
    for blank in ["", " ", "\t\n", "\u{2003}"] {
        assert!(matches!(
            store.add_skill("existing".into(), blank.into()).await,
            Err(Error::InvalidSkill)
        ));
        assert!(matches!(
            store.save_profile_with_skill("new".into(), "Synthetic candidate".into(), blank.into()).await,
            Err(Error::InvalidSkill)
        ));
        assert_eq!(store.read_profile("new".into()).await.unwrap(), None);
    }
    let conn = rusqlite::Connection::open(&path).unwrap();
    let count: i64 = conn.query_row("SELECT count(*) FROM profile_skill", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn validation_and_concurrent_writes() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().join("poc.sqlite"));
    store.migrate().await.unwrap();
    assert!(matches!(store.save_profile("bad".into(), " ".into()).await, Err(Error::InvalidName)));
    let (a, b) = tokio::join!(
        store.save_profile("p1".into(), "Candidate A".into()),
        store.save_profile("p2".into(), "Candidate B".into())
    );
    a.unwrap();
    b.unwrap();
    assert!(store.read_profile("p1".into()).await.unwrap().is_some());
    assert!(store.read_profile("p2".into()).await.unwrap().is_some());
}
