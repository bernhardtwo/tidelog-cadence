use std::sync::atomic::{AtomicBool, Ordering};

use cadence_host::{BlockEvent, CoreEvent};

use crate::client::Spotify;
use crate::error::SpotifyError;

#[derive(Debug, Default)]
pub struct BlockMusic {
    paused_with_block: AtomicBool,
}

impl BlockMusic {
    pub async fn follow(&self, event: &CoreEvent, spotify: &Spotify) -> Result<(), SpotifyError> {
        let CoreEvent::Block(event) = event else {
            return Ok(());
        };
        match event {
            BlockEvent::Paused { .. } => {
                if spotify.connected()? && spotify.player().await?.is_playing {
                    spotify.pause().await?;
                    self.paused_with_block.store(true, Ordering::SeqCst);
                }
            }
            BlockEvent::Resumed { .. } => {
                if self.paused_with_block.swap(false, Ordering::SeqCst) && spotify.connected()? {
                    spotify.play().await?;
                }
            }
            BlockEvent::Started { .. } | BlockEvent::Ended { .. } => {
                self.paused_with_block.store(false, Ordering::SeqCst);
            }
        }
        Ok(())
    }
}
