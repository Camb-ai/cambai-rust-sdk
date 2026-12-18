# Camb.ai Rust SDK

<div id="top" align="center">

   ![Banner](assets/banner5_720.jpg)
   <h3>
   <a href="https://camb.ai/"> Camb AI Website </a></h3>

</div>

The official Rust SDK for interacting with Camb AI's powerful voice and audio generation APIs. Create expressive speech, unique voices, and rich soundscapes with just a few lines of Rust.

## ✨ Features

- **Dubbing**: Dub your videos into multiple languages with voice cloning!
- **Expressive Text-to-Speech**: Convert text into natural-sounding speech using a wide range of pre-existing voices.
- **Generative Voices**: Create entirely new, unique voices from text prompts and descriptions.
- **Soundscapes from Text**: Generate ambient audio and sound effects from textual descriptions.
- Access to voice cloning, translation, and more (refer to full API documentation).

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
camb_api = { git = "https://github.com/Camb-ai/cambai-rust-sdk" }
tokio = { version = "1.0", features = ["full"] }
```

## 🔑 Authentication & Accessing Clients

To use the Camb AI SDK, you'll need an API key.

```rust
use camb_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("YOUR_CAMB_API_KEY".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
}
```

### Client with Specific MARS Pro Provider (e.g. Baseten)

You can use the **TtsProvider** pattern to switch between the default Camb.ai provider and custom providers like Baseten.

```rust
use camb_api::provider::{BasetenProvider, TtsProvider};

// Initialize custom provider
let tts_provider = BasetenProvider::new(
    "YOUR_BASETEN_API_KEY".to_string(),
    None, // Uses default production URL
);

// Unified interface call using the custom provider
// (See examples/baseten_provider.rs for full implementation)
```

## 🚀 Getting Started: Examples

NOTE: For more examples and full runnable files refer to the `examples/` directory.

### 1. Text-to-Speech (TTS)

Convert text into spoken audio using one of Camb AI's high-quality voices.

```rust
use camb_api::prelude::*;
use std::io::Write;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = APIClient::new(ClientConfig {
        api_key: Some("YOUR_API_KEY".to_string()),
        ..Default::default()
    })?;

    let mut stream = client.text_to_speech.tts(&CreateStreamTtsRequestPayload {
        text: "Hello from Camb AI!".to_string(),
        voice_id: 20303,
        language: Some(Languages::EN_US),
        speech_model: Some(CreateStreamTtsRequestPayloadSpeechModel::MarsPro),
        ..Default::default()
    }, None).await?;

    let mut file = std::fs::File::create("output.mp3")?;
    while let Some(chunk) = stream.try_next().await? {
        file.write_all(&chunk)?;
    }

    Ok(())
}
```

### 2. Text-to-Voice (Generative Voice)

Create completely new and unique voices from a textual description.

```rust
let result = client.text_to_voice.create_text_to_voice(&CreateTextToVoiceRequestPayload {
    text: "A smooth, rich baritone voice.".to_string(),
    voice_description: Some("Ideal for storytelling.".to_string()),
    ..Default::default()
}, None).await?;
```

### 3. Agentic dubbing

Set `mode` to `Agentic` to have the dubbing agent translate, voice, review and render your video. Omit `mode` for the unchanged standard pipeline, or set it to `Standard` explicitly. The optional `prompt` gives the agent direction; it does not replace `target_language` or `target_languages`, one of which is required for agentic dubbing. Other existing dubbing fields keep their meaning. Omitted `mode` and `prompt` are not sent.

Agentic task IDs start with `agent_`. Short clips can take minutes, so poll until completion before fetching the result. A run ID may not exist yet while the task is pending.

```rust
use camb_api::prelude::*;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = APIClient::new(ClientConfig {
        api_key: Some(std::env::var("CAMB_API_KEY")?),
        ..ClientConfig::default()
    })?;

    let task = client.dub.end_to_end_dubbing(&EndToEndDubbingRequestPayload {
        video_url: "https://example.com/video.mp4".to_string(),
        source_language: Languages::EN_US,
        target_languages: Some(Some(vec![Languages::FR_FR])),
        mode: Some(EndToEndDubbingRequestPayloadMode::Agentic),
        prompt: Some("Keep the tone formal.".to_string()),
        project_name: None,
        project_description: None,
        folder_id: None,
        target_language: None,
        selected_audio_tracks: None,
        add_output_as_an_audio_track: None,
        chosen_dictionaries: None,
        ai_optimization: None,
        run_id: None,
    }, None).await?;
    let task_id = task.task_id.ok_or("Dubbing response missing task_id")?;

    let run_id = loop {
        let status = client.dub.get_end_to_end_dubbing_status(
            &task_id,
            &GetEndToEndDubbingStatusQueryRequest::default(),
            None,
        ).await?;
        match status.status {
            TaskStatus::Pending => tokio::time::sleep(Duration::from_secs(10)).await,
            TaskStatus::Error => return Err(format!(
                "Dubbing failed: {:?}; {:?}", status.exception_reason, status.message,
            ).into()),
            TaskStatus::Success => break status.run_id.flatten()
                .ok_or("Successful dubbing response missing run_id")?,
        }
    };

    let result = client.dub.get_dubbed_run_info(&Some(run_id), None).await?;
    println!("{:?}", result);
    Ok(())
}
```

Agentic dubbing is live on dev and staging; production rollout is pending. SDK release should wait for that rollout.

## License

This project is licensed under the MIT License.