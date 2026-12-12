use bevy::window::RawHandleWrapper;
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub async fn pick(
    title: &'static str,
    accept: &'static str,
    start: PathBuf,
    parent: Option<RawHandleWrapper>,
) -> Result<Option<PathBuf>, String> {
    use ashpd::desktop::{file_chooser::SelectedFiles, ResponseError};
    use ashpd::zbus::connection::Builder;
    use ashpd::{Error, PortalError, WindowIdentifier};
    use std::time::Duration;

    let failed =
        |error: &dyn std::fmt::Display| format!("The folder picker didn't work ({error}).");

    // Dropping this connection withdraws a pending request when the editor closes the picker.
    let connection = Builder::session()
        .map_err(|error| failed(&error))?
        .method_timeout(Duration::from_secs(5))
        .build()
        .await
        .map_err(|error| failed(&error))?;
    // Window handles aren't Send, so they can't be held across an await on the IO pool.
    let identifier = parent.as_ref().and_then(|parent| {
        bevy::tasks::block_on(WindowIdentifier::from_raw_handle(
            &parent.get_window_handle(),
            Some(&parent.get_display_handle()),
        ))
    });
    let request = SelectedFiles::open_file()
        .title(title)
        .accept_label(accept)
        .identifier(identifier)
        .directory(true)
        .modal(true)
        .current_folder(&start)
        .map_err(|error| failed(&error))?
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
            .ok_or_else(|| "Choose a folder on this computer.".into()),
        Err(
            Error::Response(ResponseError::Cancelled) | Error::Portal(PortalError::Cancelled(_)),
        ) => Ok(None),
        Err(error) => Err(failed(&error)),
    }
}

#[cfg(not(target_os = "linux"))]
pub async fn pick(
    _title: &'static str,
    _accept: &'static str,
    _start: PathBuf,
    _parent: Option<RawHandleWrapper>,
) -> Result<Option<PathBuf>, String> {
    Err("This desktop has no folder picker.".into())
}
