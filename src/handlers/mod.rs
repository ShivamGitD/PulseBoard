use crate::models::JobApplication;
use laravel::{
    http::Redirect,
    inertia::{self, Page, props},
    model::create,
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
    create!(JobApplication {
        company: input.company,
        role: input.role,
        stack: input.stack.as_deref().unwrap_or("Rust / Full-Stack"),
        status: "applied",
        job_url: input.job_url,
    })
    .await?;

    Ok(Redirect::to("/"))
}
