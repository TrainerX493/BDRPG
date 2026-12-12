use bevy::window::RawHandleWrapper;
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub async fn pick(
    title: &'static str,
    start: PathBuf,
    parent: Option<RawHandleWrapper>,
) -> Result<Option<PathBuf>, String> {
    use ashpd::desktop::{file_chooser::SelectedFiles, ResponseError};
    use ashpd::zbus::connection::Builder;
    use ashpd::{Error, PortalError, WindowIdentifier};
    use std::time::Duration;

    // Dropping this connection withdraws a pending request when the editor closes the picker.
    let connection = Builder::session()
        .map_err(|error| error.to_string())?
        .method_timeout(Duration::from_secs(5))
        .build()
        .await
        .map_err(|error| error.to_string())?;
    let identifier = parent.as_ref().and_then(|parent| {
        bevy::tasks::block_on(WindowIdentifier::from_raw_handle(
            &parent.get_window_handle(),
            Some(&parent.get_display_handle()),
        ))
    });
    let request = SelectedFiles::open_file()
        .title(title)
        .identifier(identifier)
        .directory(true)
        .modal(true)
        .current_folder(&start)
        .map_err(|error| error.to_string())?
        .connection(Some(connection))
        .send()
        .await;
    match request.and_then(|request| request.response()) {
        Ok(selected) => selected
            .uris()
            .first()
            .and_then(|uri| url::Url::parse(uri.as_str()).ok())
            .and_then(|uri| uri.to_file_path().ok())
            .map(Some)
            .ok_or_else(|| "The picker did not return a local folder.".into()),
        Err(
            Error::Response(ResponseError::Cancelled) | Error::Portal(PortalError::Cancelled(_)),
        ) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(not(target_os = "linux"))]
pub async fn pick(
    _title: &'static str,
    _start: PathBuf,
    _parent: Option<RawHandleWrapper>,
) -> Result<Option<PathBuf>, String> {
    Err("This desktop does not use the XDG portal.".into())
}
