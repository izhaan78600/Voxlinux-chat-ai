use once_cell::sync::Lazy;
use tokio::runtime::{Builder, Runtime};

pub static RT: Lazy<Runtime> = Lazy::new(|| {
    Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime")
});
