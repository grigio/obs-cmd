use crate::error::Result;
use crate::handlers::{validate_monitor_index, CommandHandler};
use obws::requests::ui::Location::MonitorIndex as MonitorLocationIndex;
use obws::requests::ui::OpenSourceProjector;
use obws::requests::ui::OpenVideoMixProjector;
use obws::requests::ui::VideoMixType::Program as OpenVideoMixProjectorType;
use obws::Client;

/// Handler for fullscreen projector commands
pub struct FullscreenProjectorHandler {
    pub monitor_index: u8,
    pub windowed: bool,
}

#[async_trait::async_trait]
impl CommandHandler for FullscreenProjectorHandler {
    async fn execute(&self, client: &Client) -> Result<()> {
        // A windowed projector is opened by omitting the location: the obs-websocket v5
        // spec documents monitorIndex as optional with default behavior
        // "-1: Opens projector in windowed mode", so no monitor lookup is needed.
        if !self.windowed {
            let monitor_list = client
                .ui()
                .list_monitors()
                .await
                .map_err(|e| crate::error::ObsCmdError::ConnectionError(e))?;
            validate_monitor_index(&monitor_list, self.monitor_index)?;
        }

        client
            .ui()
            .open_video_mix_projector(OpenVideoMixProjector {
                r#type: OpenVideoMixProjectorType,
                location: if self.windowed {
                    None
                } else {
                    Some(MonitorLocationIndex(self.monitor_index as i32))
                },
            })
            .await
            .map_err(|e| crate::error::ObsCmdError::ConnectionError(e))?;

        if self.windowed {
            println!("Opened windowed projector");
        } else {
            println!(
                "Opened fullscreen projector on monitor {}",
                self.monitor_index
            );
        }
        println!("Projector operation completed successfully");
        Ok(())
    }

    fn description(&self) -> &'static str {
        if self.windowed {
            "Open windowed projector"
        } else {
            "Open fullscreen projector"
        }
    }
}

/// Handler for source projector commands
pub struct SourceProjectorHandler {
    pub name: String,
    pub monitor_index: u8,
    pub windowed: bool,
}

#[async_trait::async_trait]
impl CommandHandler for SourceProjectorHandler {
    async fn execute(&self, client: &Client) -> Result<()> {
        // See the comment in FullscreenProjectorHandler: omitting the location
        // opens the projector in windowed mode per the obs-websocket v5 spec.
        if !self.windowed {
            let monitor_list = client
                .ui()
                .list_monitors()
                .await
                .map_err(|e| crate::error::ObsCmdError::ConnectionError(e))?;
            validate_monitor_index(&monitor_list, self.monitor_index)?;
        }

        client
            .ui()
            .open_source_projector(OpenSourceProjector {
                source: self.name.as_str().into(),
                location: if self.windowed {
                    None
                } else {
                    Some(MonitorLocationIndex(self.monitor_index as i32))
                },
            })
            .await
            .map_err(|e| crate::error::ObsCmdError::ConnectionError(e))?;

        if self.windowed {
            println!("Opened windowed projector for '{}'", self.name);
        } else {
            println!(
                "Opened source projector for '{}' on monitor {}",
                self.name, self.monitor_index
            );
        }
        println!("Projector operation completed successfully");
        Ok(())
    }

    fn description(&self) -> &'static str {
        if self.windowed {
            "Open windowed source projector"
        } else {
            "Open source projector"
        }
    }
}
