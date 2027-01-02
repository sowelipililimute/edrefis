use bevy::prelude::*;
use lightyear::prelude::*;

pub const MAX_LAG_TICKS: u16 = 20;

pub fn update_lag_wait(
    timeline: SyncedLocalTimeline,
    checkpoints: Res<ReplicationCheckpointMap>,
    mut wait: ResMut<PredictionWindowWait>,
) {
    wait.update(
        timeline.tick(),
        checkpoints.last_confirmed_tick(),
        MAX_LAG_TICKS,
    );
}
