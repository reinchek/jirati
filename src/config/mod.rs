use inquire::Password;
use serde_json::{json, Value};
use std::fs;

const CONFIG_FILE: &str = ".config.json";

#[derive(Debug)]
pub struct Config {
    pub config: Option<Value>, // Serde value "object"
}

impl Config {
    /// Create a new `Config` instance.
    ///
    /// If the configuration file exists and is not empty, it will be loaded and returned.
    /// If the configuration file exists but is empty, it will be populated with default values and returned.
    /// If the configuration file does not exist, it will be created with default values and returned.
    ///
    /// # Errors
    ///
    /// Panics if the configuration file cannot be read or written.
    /// Panics if the configuration file contains invalid JSON.
    /// Panics if the default values cannot be written to the configuration file.
    pub fn new() -> Self {
        match fs::read_to_string(CONFIG_FILE) {
            Ok(contents) if !contents.is_empty() => match serde_json::from_str(&contents) {
                Ok(config) => Self {
                    config: Some(config),
                },
                Err(e) => panic!("Invalid JSON in {}: {}", CONFIG_FILE, e),
            },
            Ok(_) => {
                // File exists but is empty
                let huggingface_api_key = Password::new("Hugging Face Access Token (visit https://huggingface.co/settings/token to get one)")
                    .prompt()
                    .unwrap_or_else(|e| panic!("Failed to read input: {}", e));

                let config = Self {
                    config: Some(json!({
                        "HUGGINGFACE_API_KEY": huggingface_api_key,
                    })),
                };
                config.update();
                config
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // File doesn't exist, create it with default config
                let config = Self { config: None };
                if let Err(e) = fs::write(CONFIG_FILE, "{}") {
                    panic!("Failed to create {}: {}", CONFIG_FILE, e);
                }
                config
            }
            Err(e) => {
                panic!("Failed to read {}: {}", CONFIG_FILE, e);
            }
        }
    }

    fn file_write(&self, contents: String) -> bool {
        match fs::write(CONFIG_FILE, contents) {
            Ok(_) => true,
            Err(err) => {
                eprintln!("{err}");
                false
            }
        }
    }

    fn get_file_contents(&self) -> String {
        fs::read_to_string(CONFIG_FILE).unwrap()
    }

    /// Open the file and returns [`Config`].
    ///
    /// # Panics
    ///
    /// Panics if the file cannot be read.
    pub fn open(&mut self) -> &mut Self {
        let file_contents = self.get_file_contents();
        self.config = Some(serde_json::from_str(file_contents.as_str()).unwrap());

        self
    }

    /// Update the file with the current configuration.
    ///
    /// # Panics
    ///
    /// Panics if the file cannot be written.
    pub fn update(&self) -> &Self {
        self.file_write(self.config.clone().unwrap().to_string());

        self
    }

    /// Returns the default remote from the configuration file.
    ///
    /// # Returns
    ///
    /// A `String` containing the default remote.
    ///
    /// # Panics
    ///
    /// Panics if the configuration file does not contain a "DEFAULT_REMOTE" entry.
    /// Panics if the file cannot be read.
    pub fn get_default_remote(&self) -> String {
        self.config
            .clone()
            .unwrap()
            .get("DEFAULT_REMOTE")
            .unwrap_or(&Value::from("".to_string()))
            .clone()
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Returns the default message from the configuration file.
    ///
    /// # Returns
    ///
    /// The default message as a `Value` object.
    ///
    /// # Panics
    ///
    /// Panics if the configuration file does not contain a "DEFAULT_MESSAGE" entry.
    /// Panics if the file cannot be read.
    ///
    pub fn get_default_message(&self) -> Value {
        self.config
            .clone()
            .unwrap()
            .get("DEFAULT_MESSAGE")
            .unwrap()
            .clone()
    }

    /// Set the default message.
    ///
    /// # Panics
    ///
    /// Panics if the file cannot be written.
    pub fn set_default_message(&mut self, value: String) {
        if let Some(config) = &self.config {
            match config {
                Value::Object(config_map) => {
                    let mut new_config = config_map.clone();
                    new_config.insert("DEFAULT_MESSAGE".to_string(), json!(value));
                    self.config = Some(Value::Object(new_config));
                    self.update();
                }
                _ => panic!("Invalid configuration format"),
            }
        }
    }

    /// Set the default remote.
    ///
    /// # Panics
    ///
    /// Panics if the file cannot be written.
    pub fn set_default_remote(&mut self, value: String) {
        if let Some(config) = &self.config {
            match config {
                Value::Object(config_map) => {
                    let mut new_config = config_map.clone();
                    new_config.insert("DEFAULT_REMOTE".to_string(), json!(value));
                    self.config = Some(Value::Object(new_config));
                    self.update();
                }
                _ => panic!("Invalid configuration format"),
            }
        }
    }

    /// Returns the Hugging Face API key from the configuration file.
    ///
    /// # Panics
    ///
    /// Panics if the configuration file does not contain a "HUGGINGFACE_API_KEY" entry.
    pub fn get_huggingface_api_key(&self) -> String {
        self.config
            .clone()
            .unwrap()
            .get("HUGGINGFACE_API_KEY")
            .unwrap()
            .clone()
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Sets the Hugging Face API key in the configuration file.
    ///
    /// # Panics
    ///
    /// Panics if the configuration file does not contain a "HUGGINGFACE_API_KEY" entry.
    /// Panics if the file cannot be written.
    pub fn set_huggingface_api_key(&mut self, value: String) {
        if let Some(config) = &self.config {
            match config {
                Value::Object(config_map) => {
                    let mut new_config = config_map.clone();
                    new_config.insert("HUGGINGFACE_API_KEY".to_string(), json!(value));
                    self.config = Some(Value::Object(new_config));
                    self.update();
                }
                _ => panic!("Invalid configuration format"),
            }
        }
    }
}
