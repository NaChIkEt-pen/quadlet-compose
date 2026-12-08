use podman_rest_client::v5::Client;
use podman_rest_client::v5::models::LibpodImagesRemoveReport;
use podman_rest_client::v5::params::ImageDeleteLibpod;
use std::collections::HashSet;

mod worker;

pub async fn prune_main() {
    let client = podman_rest_client::PodmanRestClient::new(
        podman_rest_client::Config::guess().await.unwrap(),
    )
    .await
    .unwrap();

    let images = client.v5().image_list_libpod(None).await.unwrap();

    let containers = client
        .v5()
        .containers()
        .container_list_libpod(None)
        .await
        .unwrap();

    let mut images_inuse_set: HashSet<String> = HashSet::new();

    for item in &containers {
        if let Some(container_image_id) = &item.image_id {
            images_inuse_set.insert(container_image_id.to_string());
        }
    }

    let mut unused_images: Vec<String> = Vec::new();

    for item in &images {
        let temp_item = &item.id;
        if let Some(image_id) = &temp_item {
            if !images_inuse_set.contains(image_id) {
                unused_images.push(image_id.to_string());
            }
        }
    }

    for item in unused_images {
        let result_s = client
            .images()
            .image_delete_libpod(&item, Some(ImageDeleteLibpod { force: Some(false) }))
            .await
            .unwrap();

        let LibpodImagesRemoveReport {
            deleted,
            errors,
            exit_code,
            untagged,
        } = result_s;

        let _deleted = deleted.unwrap_or_default();
        let errors = errors.unwrap_or_default();
        let _untagged = untagged.unwrap_or_default();
        let exit_code = exit_code.unwrap_or(0);

        if exit_code != 0 || !errors.is_empty() {
            println!(
                "removing {item} failed (exit code {exit_code}): {}",
                errors.join("; ")
            );
        } else {
            println!("Delete Image: {}", item);
        }
    }
}
