use std::{error::Error, io, iter, os::fd::{AsFd, AsRawFd, OwnedFd}, sync::Arc, time::Duration};



use anyhow::Context as _;
use futures::future::join_all;
use log::{error, info, warn};
use object_store::{GetResult, ObjectStoreExt as _, aws::AmazonS3, path::Path as ObjPath};

use tokio::{fs, join, task::{JoinError, JoinSet}};
use crate::{context::Context, event_loop::{ignored_events::IgnoredEvents, pull_remote::{Delta, RemoteDeltas, temp_file::{self, TempFile}}}, notify::{ephemeral_channel::EphemeralSender, event::IgnoredEvent, event_kind::IgnoredEventKind}, util::arc_path::{ArcPath, RelPath}};



pub async fn write_deltas(ctx: &Context, remote_deltas: RemoteDeltas) -> RemoteDeltas {
    let tasks = JoinSet::new();
    
    for delta in remote_deltas {
        tasks.spawn(async move {
            let res = match delta.entry.is_deleted() {
                false => update(ctx, &delta).await,
                true if *ctx.config.ignore_deletions() => Ok(()),
                true => delete(ctx, &delta).await,
            };
            (delta, res)
        });
    }
    tasks.join_all().await.into_iter().filter_map(|(delta, res)| {
        if let Err(err) = res {
            log_failed_task(&delta, err);
            return None;
        }
        Some(delta)
    }).collect()
}





async fn update(ctx: &Context, rel_path: RelPath) -> anyhow::Result<()> {
    
    
    let local_path = ctx.paths.sync_dir.join(&rel_path);
    let (get_result, tmp_file) = join!(
        ctx.object_store.get(rel_path.into()), // Todo: use into_anyhow
        TempFile::create(local_path) // Todo: use into_anyhow
    );
    let (get_result, tmp_file) = (get_result?, tmp_file?);
    
    tmp_file.write_chunks(get_result.into_stream()).await?.save()?;
    Ok(())
}









async fn delete(ctx: &Context, delta: &Delta) -> anyhow::Result<()> {
    let local_path = ctx.paths.sync_dir.join(&delta.path);
    match fs::metadata(&local_path).await {
        Ok(metadata) if metadata.is_dir() => {
            fs::remove_dir_all(local_path).await?;
            Ok(())
        }
        Ok(_) => {
            fs::remove_file(local_path).await?;
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

fn log_failed_task(delta: &Delta, err: anyhow::Error) {
    let delta_type = if delta.entry.is_deleted() { "delete" } else { "update" };
    warn!("skipping local {} for `{}`, err: {}", delta_type, delta.path, err);
}