use async_trait::async_trait;
use anyhow::Result;
use bytes::Bytes;

#[async_trait]
pub trait ArtifactStorage: Send + Sync + 'static {
    async fn put(&self, key: &str, data: Bytes) -> Result<()>;
    async fn get(&self, key: &str) -> Result<Bytes>;
    async fn exists(&self, key: &str) -> Result<bool>;
}

// Simple local filesystem adapter
pub mod local {
    use super::ArtifactStorage;
    use async_trait::async_trait;
    use anyhow::{Result, Context};
    use tokio::fs;
    use tokio::io::AsyncWriteExt;
    use bytes::Bytes;
    use std::path::{PathBuf, Path};

    #[derive(Clone)]
    pub struct LocalFilesystem {
        pub root: PathBuf,
    }

    impl LocalFilesystem {
        pub fn new<P: AsRef<Path>>(root: P) -> Self {
            Self { root: root.as_ref().to_path_buf() }
        }

        fn path_for(&self, key: &str) -> PathBuf {
            self.root.join(key)
        }
    }

    #[async_trait]
    impl ArtifactStorage for LocalFilesystem {
        async fn put(&self, key: &str, data: Bytes) -> Result<()> {
            let p = self.path_for(key);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).await.context("create dirs")?;
            }
            let mut f = fs::File::create(&p).await.context("create file")?;
            f.write_all(&data).await.context("write file")?;
            Ok(())
        }

        async fn get(&self, key: &str) -> Result<Bytes> {
            let p = self.path_for(key);
            let data = fs::read(&p).await.context("read file")?;
            Ok(Bytes::from(data))
        }

        async fn exists(&self, key: &str) -> Result<bool> {
            let p = self.path_for(key);
            Ok(p.exists())
        }
    }
}
