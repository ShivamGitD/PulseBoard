use crate::{jobs::ScheduleFollowUp, models::JobApplication};
use laravel::{
    db,
    http::Redirect,
    inertia::{self, Page, props},
    model::create,
    prelude::*,
    validation::Valid,
};

#[laravel::input]
#[validate(anyone)]
pub struct StoreApplication {
    #[validate(required, max_length(120))]
    pub company: String,

    #[validate(required, max_length(120))]
    pub role: String,

    #[validate(max_length(120))]
    pub stack: Option<String>,

    #[validate(max_length(500))]
    pub job_url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateApplicationStatus {
    #[validate(required, one_of("applied", "interview", "offer", "rejected"))]
    pub status: String,
}

pub async fn dashboard() -> laravel::Result<Page> {
    let applications = JobApplication::query()
        .order_by(JobApplication::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            appName => "PulseBoard",
            activeApplications => applications.len() as u32,
            applications => applications,
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreApplication>) -> laravel::Result<Redirect> {
    let created = create!(JobApplication {
        company: input.company,
        role: input.role,
        stack: input.stack.as_deref().unwrap_or("Rust / Full-Stack"),
        status: "applied",
        job_url: input.job_url,
    })
    .await?;

    // Dispatches to SQLite queue; change 10.seconds() to 7.days() for production use
    ScheduleFollowUp {
        application_id: created.id,
    }
    .dispatch()
    .delay(7.days())
    .await?;

    Ok(Redirect::to("/"))
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(input): Valid<UpdateApplicationStatus>,
) -> laravel::Result<Redirect> {
    let _ = JobApplication::find_or_fail(id).await?;
    let status = input.status;

    db::query!(
        "UPDATE job_applications SET status = {status}, follow_up_due = 0, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;

    Ok(Redirect::to("/"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let _ = JobApplication::find_or_fail(id).await?;

    db::query!("DELETE FROM job_applications WHERE id = {id}")
        .delete()
        .await?;

    Ok(Redirect::to("/"))
}
