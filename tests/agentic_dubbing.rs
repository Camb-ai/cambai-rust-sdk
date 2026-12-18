use camb_api::prelude::*;

fn request() -> EndToEndDubbingRequestPayload {
    EndToEndDubbingRequestPayload {
        video_url: "https://example.com/video.mp4".to_string(),
        source_language: Languages::EN_US,
        target_languages: Some(Some(vec![Languages::FR_FR])),
        project_name: None,
        project_description: None,
        folder_id: None,
        target_language: None,
        selected_audio_tracks: None,
        add_output_as_an_audio_track: None,
        chosen_dictionaries: None,
        ai_optimization: None,
        run_id: None,
        mode: None,
        prompt: None,
    }
}

#[test]
fn explicit_dubbing_modes_and_prompt_serialize() {
    for (mode, wire_value) in [
        (EndToEndDubbingRequestPayloadMode::Standard, "standard"),
        (EndToEndDubbingRequestPayloadMode::Agentic, "agentic"),
    ] {
        let mut request = request();
        request.mode = Some(mode.clone());
        request.prompt = Some("Keep the tone formal.".to_string());
        let value = serde_json::to_value(&request).unwrap();

        assert_eq!(value["mode"], wire_value);
        assert_eq!(value["prompt"], "Keep the tone formal.");
        assert_eq!(value["target_languages"], json!([Languages::FR_FR]));
        assert_eq!(mode.to_string(), wire_value);
        assert_eq!(serde_json::from_value::<EndToEndDubbingRequestPayload>(value).unwrap(), request);
    }
}

#[test]
fn omitted_dubbing_options_are_not_serialized() {
    let request = request();
    let value = serde_json::to_value(&request).unwrap();

    assert_eq!(value, json!({
        "video_url": request.video_url,
        "source_language": Languages::EN_US,
        "target_languages": [Languages::FR_FR],
    }));
    let decoded: EndToEndDubbingRequestPayload = serde_json::from_value(value).unwrap();
    assert_eq!(decoded.mode, None);
    assert_eq!(decoded.prompt, None);
}

#[test]
fn agentic_error_status_preserves_object_message() {
    for side in [json!("agent"), json!("run"), json!(null)] {
        let message = json!({
            "side": side,
            "detail": "Dubbing failed",
            "agent": {"status": "ERROR", "steps": [{"detail": "Render failed"}]},
        });
        let value = json!({
            "status": "ERROR",
            "run_id": 42,
            "exception_reason": null,
            "message": message,
        });
        let status: OrchestratorPipelineResult = serde_json::from_value(value).unwrap();

        assert_eq!(status.status, TaskStatus::Error);
        assert_eq!(status.run_id.flatten(), Some(42));
        let decoded_message = status.message.unwrap().unwrap();
        assert!(decoded_message.is_map0());
        assert_eq!(serde_json::to_value(decoded_message).unwrap(), message);
    }
}

#[test]
fn pending_without_run_id_and_legacy_string_message_still_decode() {
    let pending: OrchestratorPipelineResult = serde_json::from_value(json!({
        "status": "PENDING",
    })).unwrap();
    assert_eq!(pending.status, TaskStatus::Pending);
    assert_eq!(pending.run_id.flatten(), None);

    let status: OrchestratorPipelineResult = serde_json::from_value(json!({
        "status": "SUCCESS",
        "run_id": 42,
        "message": "Done",
    })).unwrap();
    assert_eq!(status.status, TaskStatus::Success);
    assert_eq!(status.message.unwrap().unwrap().as_string().unwrap(), "Done");
}
