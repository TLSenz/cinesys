pub struct Settings {
    pub database_setting: DatabaseSettings,
    pub application_settings: ApplicationSettings,
}
#[derive(Deserialize, Serialize)]
pub struct DatabaseSettings {
    pub host: String,
    pub username: String,
    pub password: String,
    pub name: String,
    pub port: u16,
}

#[derive(Deserializem Serialize)]
pub struct ApplicationSettings {
    pub host: String,
    pub port: u16,
}
