// SPDX-License-Identifier: MIT

use super::{
    ArchiveError, archive_failed, destination::ExtractionDestination, extraction::ArchiveOutcome,
};
use crate::sandbox::sevenzip::{self, Failure};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[cfg(test)]
mod tests;

pub(super) struct Request<'a> {
    pub archive: &'a Path,
    pub destination: &'a Path,
    pub name: &'a str,
    pub password: Option<&'a str>,
    pub progress: &'a AtomicUsize,
    pub total: &'a AtomicUsize,
    pub cancelled: &'a AtomicBool,
}

pub(super) fn extract(
    request: Request<'_>,
) -> Result<ArchiveOutcome<Option<String>>, ArchiveError> {
    let destination = ExtractionDestination::open(request.destination)?;
    let (name, staging) = destination.create_staging()?;
    request
        .total
        .store(crate::services::ARCHIVE_PERCENT_TOTAL, Ordering::Relaxed);
    let result = sevenzip::extract(sevenzip::Request {
        archive: request.archive,
        output: &staging.pinned_path(),
        password: request.password,
        progress: request.progress,
        cancelled: request.cancelled,
    });
    if matches!(result, Err(Failure::Password)) {
        destination.remove_staging(&name)?;
        return Err(if request.password.is_some() {
            ArchiveError::IncorrectPassword(super::MAYBE_BAD_PASSWORD.into())
        } else {
            ArchiveError::PasswordRequired(super::PASSWORD_REQUIRED.into())
        });
    }
    if result.is_err() && destination.remove_empty_staging(&name)? {
        return match result {
            Err(Failure::Cancelled) => Err(ArchiveError::Cancelled),
            Err(Failure::Other(message)) => Err(archive_failed(message)),
            _ => unreachable!(),
        };
    }
    let folder = destination.publish_staging_as_folder(&name, request.name)?;
    match result {
        Ok(()) => {
            request.progress.store(100, Ordering::Relaxed);
            Ok(ArchiveOutcome::Completed(Some(folder)))
        }
        Err(Failure::Cancelled) => Ok(ArchiveOutcome::Cancelled {
            completed: Vec::new(),
            failed: vec![crate::model::Location::local(
                request.destination.join(folder),
            )],
            not_attempted: Vec::new(),
        }),
        Err(Failure::Other(message)) => Err(archive_failed(crate::i18n::join_sentences(
            &message,
            &rust_i18n::t!("Extracted entries remain in “%{folder}”.", folder = folder),
        ))),
        Err(Failure::Password) => unreachable!(),
    }
}
