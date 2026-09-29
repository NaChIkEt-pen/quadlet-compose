mod worker;
use crate::commands::worker as shared_worker;

pub fn up_main(file_path: &str) {
    let _result = shared_worker::shared_worker_parser(file_path);
}