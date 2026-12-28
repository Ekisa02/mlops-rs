use mlops_rs::storage::local::LocalFilesystem;
use bytes::Bytes;
use tempfile::tempdir;

#[tokio::test]
async fn local_put_get_exists() {
    let dir = tempdir().unwrap();
    let storage = LocalFilesystem::new(dir.path());
    let key = "models/test.bin";
    let data = Bytes::from("hello");
    storage.put(key, data.clone()).await.unwrap();
    assert!(storage.exists(key).await.unwrap());
    let got = storage.get(key).await.unwrap();
    assert_eq!(got, data);
}
