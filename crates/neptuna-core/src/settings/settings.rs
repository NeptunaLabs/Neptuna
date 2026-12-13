use neptuna_db::{settings::Settings as AppSettings, user::User};

#[derive(Clone)]
pub struct Settings {
    db: toasty::Db,
}

impl Settings {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn upsert(&self) -> Result<AppSettings, toasty::Error> {
        let settings = AppSettings::all()
            .first()
            .exec(&mut self.db.clone())
            .await?;

        let settings = match settings {
            Some(settings) => settings,
            None => {
                toasty::create!(AppSettings {})
                    .exec(&mut self.db.clone())
                    .await?
            }
        };

        Ok(settings)
    }

    pub async fn update(&self, registration_open: bool) -> Result<AppSettings, toasty::Error> {
        let mut settings = self.upsert().await?;

        settings
            .update()
            .registration_open(registration_open)
            .exec(&mut self.db.clone())
            .await?;

        Ok(settings)
    }

    pub async fn registration_open(&self) -> Result<bool, toasty::Error> {
        let user_count = User::all().count().exec(&mut self.db.clone()).await?;

        if user_count == 0 {
            return Ok(true);
        }

        let settings = self.upsert().await?;

        Ok(settings.registration_open)
    }
}
