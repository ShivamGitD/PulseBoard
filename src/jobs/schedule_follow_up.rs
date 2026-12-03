use crate::models::JobApplication;
use laravel::{
    db,
    queue::{Queueable, job},
};

#[derive(Queueable)]
pub struct ScheduleFollowUp {
    pub application_id: i64,
}

#[job(
    queue = "default",
    tries = 3,
    backoff = [10.seconds(), 1.minutes()],
    timeout = 30.seconds(),
)]
impl ScheduleFollowUp {
    async fn handle(self) -> laravel::Result<()> {
        let app = JobApplication::find_or_fail(self.application_id).await?;

        // Only flag for follow-up if the application is still waiting in "applied" status
        if app.status == "applied" {
            let id = self.application_id;
            db::query!(
                "UPDATE job_applications SET follow_up_due = 1, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
            )
            .update()
            .await?;
        }

        Ok(())
    }
}
