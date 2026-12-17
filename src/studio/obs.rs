//! OBS Studio-grade Scene Composer, Device Discovery, Audio Mixer & Live Recording/Streaming Engine

use anyhow::{anyhow, Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::{build_ffmpeg_audio_filter_chain, AudioDspOptions};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObsDeviceInfo {
    pub id: String,
    pub name: String,
    pub kind: String, // "mic" | "desktop" | "webcam" | "display"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObsSource {
    pub id: String,
    pub name: String,
    pub kind: String, // "display" | "webcam" | "mic" | "desktop_audio" | "text" | "image"
    pub device_id: String,
    pub visible: bool,
    pub muted: bool,
    pub volume: f32, // 0.0 .. 1.5
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    #[serde(default)]
    pub text_value: String,
    #[serde(default)]
    pub file_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObsScene {
    pub id: String,
    pub name: String,
    pub sources: Vec<ObsSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObsCaptureRequest {
    pub mode: String, // "record_video" | "record_audio" | "stream_rtmp"
    pub output_path: String,
    #[serde(default)]
    pub stream_url: String,
    #[serde(default)]
    pub display_input: String, // e.g. ":0.0"
    #[serde(default)]
    pub capture_width: u32,
    #[serde(default)]
    pub capture_height: u32,
    #[serde(default)]
    pub capture_x: i32,
    #[serde(default)]
    pub capture_y: i32,
    #[serde(default)]
    pub fps: u32,
    #[serde(default)]
    pub video_bitrate_kbps: u32,
    #[serde(default)]
    pub encoder_preset: String, // "ultrafast" | "veryfast" | "medium"
    #[serde(default)]
    pub include_display: bool,
    #[serde(default)]
    pub include_webcam: bool,
    #[serde(default)]
    pub webcam_device: String,
    #[serde(default)]
    pub webcam_pip_width: u32,
    #[serde(default)]
    pub include_mic: bool,
    #[serde(default)]
    pub mic_device: String,
    #[serde(default)]
    pub mic_volume: f32,
    #[serde(default)]
    pub include_desktop_audio: bool,
    #[serde(default)]
    pub desktop_device: String,
    #[serde(default)]
    pub desktop_volume: f32,
    #[serde(default)]
    pub overlay_text: String,
    #[serde(default)]
    pub overlay_image: String,
    #[serde(default)]
    pub audio_dsp: AudioDspOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObsRuntimeStatus {
    pub active: bool,
    pub mode: String,
    pub output_path: String,
    pub elapsed_secs: i64,
    pub last_output_path: String,
    pub status_message: String,
}

pub struct ObsSession {
    child: Option<Child>,
    started_at: Option<std::time::Instant>,
    pub active_mode: String,
    pub current_output: String,
    pub last_output: String,
    pub status_message: String,
}

impl Default for ObsSession {
    fn default() -> Self {
        Self {
            child: None,
            started_at: None,
            active_mode: String::new(),
            current_output: String::new(),
            last_output: String::new(),
            status_message: "OBS Studio idle".to_string(),
        }
    }
}

impl Drop for ObsSession {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

impl ObsSession {
    pub fn refresh_liveness(&mut self) {
        if let Some(child) = &mut self.child {
            if let Ok(Some(status)) = child.try_wait() {
                let finished = self.current_output.clone();
                if !finished.is_empty() && Path::new(&finished).exists() {
                    self.last_output = finished;
                }
                self.child = None;
                self.started_at = None;
                self.status_message = if status.success() {
                    format!("Recording saved: {}", self.last_output)
                } else {
                    format!("Capture process exited ({})", status)
                };
            }
        }
    }

    pub fn status(&mut self) -> ObsRuntimeStatus {
        self.refresh_liveness();
        let active = self.child.is_some();
        let elapsed_secs = if active {
            self.started_at
                .map(|s| s.elapsed().as_secs() as i64)
                .unwrap_or(0)
        } else {
            0
        };
        ObsRuntimeStatus {
            active,
            mode: self.active_mode.clone(),
            output_path: self.current_output.clone(),
            elapsed_secs,
            last_output_path: self.last_output.clone(),
            status_message: self.status_message.clone(),
        }
    }

    pub fn start(&mut self, req: &ObsCaptureRequest) -> Result<ObsRuntimeStatus> {
        self.refresh_liveness();
        if self.child.is_some() {
            return Err(anyhow!("Capture is already active; stop it first."));
        }

        let target = if req.mode == "stream_rtmp" {
            if req.stream_url.trim().is_empty() {
                return Err(anyhow!("Enter a valid RTMP/SRT stream URL."));
            }
            req.stream_url.trim().to_string()
        } else {
            let p = PathBuf::from(&req.output_path);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent)?;
            }
            req.output_path.clone()
        };

        let args = build_obs_ffmpeg_args(req, &target)?;
        let child = Command::new("ffmpeg")
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("Failed to launch ffmpeg for OBS capture")?;

        self.child = Some(child);
        self.started_at = Some(std::time::Instant::now());
        self.active_mode = req.mode.clone();
        self.current_output = target.clone();
        self.status_message = if req.mode == "stream_rtmp" {
            format!("Live streaming to {}", target)
        } else {
            format!("Recording to {}", target)
        };
        Ok(self.status())
    }

    pub fn stop(&mut self) -> Result<ObsRuntimeStatus> {
        self.refresh_liveness();
        if let Some(mut child) = self.child.take() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"q\n");
                let _ = stdin.flush();
            }
            for _ in 0..30 {
                if let Ok(Some(_)) = child.try_wait() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            if let Ok(None) = child.try_wait() {
                let _ = child.kill();
                let _ = child.wait();
            }
            if !self.current_output.is_empty() && Path::new(&self.current_output).exists() {
                self.last_output = self.current_output.clone();
            }
            self.started_at = None;
            self.status_message = if self.last_output.is_empty() {
                "OBS capture stopped".to_string()
            } else {
                format!("Saved capture: {}", self.last_output)
            };
        }
        Ok(self.status())
    }
}

pub fn build_obs_ffmpeg_args(req: &ObsCaptureRequest, target: &str) -> Result<Vec<String>> {
    let mut args: Vec<String> = vec!["-y".to_string()];
    let fps = req.fps.clamp(10, 120);
    let audio_only = req.mode == "record_audio";

    let mut video_idx: Option<usize> = None;
    let mut webcam_idx: Option<usize> = None;
    let mut mic_idx: Option<usize> = None;
    let mut desktop_idx: Option<usize> = None;
    let mut next_input = 0usize;

    if !audio_only && req.include_display {
        let disp = if req.display_input.trim().is_empty() {
            std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string())
        } else {
            req.display_input.trim().to_string()
        };
        let (w, h) = if req.capture_width >= 320 && req.capture_height >= 240 {
            (req.capture_width, req.capture_height)
        } else {
            detect_screen_resolution()
        };
        let grab_input = format!("{}+{},{}", disp, req.capture_x.max(0), req.capture_y.max(0));
        args.extend([
            "-f".into(),
            "x11grab".into(),
            "-framerate".into(),
            fps.to_string(),
            "-video_size".into(),
            format!("{}x{}", w, h),
            "-i".into(),
            grab_input,
        ]);
        video_idx = Some(next_input);
        next_input += 1;
    }

    if !audio_only && req.include_webcam && !req.webcam_device.trim().is_empty() {
        args.extend([
            "-f".into(),
            "v4l2".into(),
            "-framerate".into(),
            fps.min(30).to_string(),
            "-i".into(),
            req.webcam_device.trim().to_string(),
        ]);
        webcam_idx = Some(next_input);
        next_input += 1;
    }

    if req.include_mic && !req.mic_device.trim().is_empty() {
        args.extend([
            "-f".into(),
            "pulse".into(),
            "-i".into(),
            req.mic_device.trim().to_string(),
        ]);
        mic_idx = Some(next_input);
        next_input += 1;
    }

    if req.include_desktop_audio && !req.desktop_device.trim().is_empty() {
        args.extend([
            "-f".into(),
            "pulse".into(),
            "-i".into(),
            req.desktop_device.trim().to_string(),
        ]);
        desktop_idx = Some(next_input);
    }

    if video_idx.is_none() && webcam_idx.is_none() && mic_idx.is_none() && desktop_idx.is_none() {
        return Err(anyhow!("Enable at least one video or audio source."));
    }

    let mut filter_parts: Vec<String> = Vec::new();
    let mut final_video_label: Option<String> = None;

    match (video_idx, webcam_idx) {
        (Some(vi), Some(wi)) => {
            let pip_w = req.webcam_pip_width.clamp(160, 640);
            filter_parts.push(format!("[{}:v]format=yuv420p[basev]", wi));
            filter_parts.push(format!("[basev]scale={}:-2[pip]", pip_w));
            filter_parts.push(format!("[{}:v][pip]overlay=W-w-24:H-h-24[vcomp]", vi));
            final_video_label = Some("[vcomp]".to_string());
        }
        (Some(vi), None) => {
            filter_parts.push(format!("[{}:v]format=yuv420p[vcomp]", vi));
            final_video_label = Some("[vcomp]".to_string());
        }
        (None, Some(wi)) => {
            filter_parts.push(format!("[{}:v]format=yuv420p[vcomp]", wi));
            final_video_label = Some("[vcomp]".to_string());
        }
        (None, None) => {}
    }

    if let Some(ref vlabel) = final_video_label {
        if !req.overlay_text.trim().is_empty() {
            let safe_txt = req
                .overlay_text
                .replace('\\', "\\\\")
                .replace(':', "\\:")
                .replace('\'', "\\'");
            filter_parts.push(format!(
                "{}drawtext=text='{}':fontcolor=white:fontsize=26:box=1:boxcolor=0x00000099:boxborderw=8:x=24:y=H-th-24[vout]",
                vlabel, safe_txt
            ));
            final_video_label = Some("[vout]".to_string());
        }
    }

    let mut final_audio_label: Option<String> = None;
    let mic_dsp_filters = build_ffmpeg_audio_filter_chain(&req.audio_dsp, 1.0, None);
    match (mic_idx, desktop_idx) {
        (Some(mi), Some(di)) => {
            let mut m_chain = vec![format!("volume={:.2}", req.mic_volume.clamp(0.0, 2.0))];
            m_chain.extend(mic_dsp_filters);
            filter_parts.push(format!("[{}:a]{}[mica]", mi, m_chain.join(",")));
            filter_parts.push(format!(
                "[{}:a]volume={:.2}[deska]",
                di,
                req.desktop_volume.clamp(0.0, 2.0)
            ));
            filter_parts.push("[mica][deska]amix=inputs=2:duration=longest:normalize=0[aout]".to_string());
            final_audio_label = Some("[aout]".to_string());
        }
        (Some(mi), None) => {
            let mut m_chain = vec![format!("volume={:.2}", req.mic_volume.clamp(0.0, 2.0))];
            m_chain.extend(mic_dsp_filters);
            filter_parts.push(format!("[{}:a]{}[aout]", mi, m_chain.join(",")));
            final_audio_label = Some("[aout]".to_string());
        }
        (None, Some(di)) => {
            filter_parts.push(format!(
                "[{}:a]volume={:.2}[aout]",
                di,
                req.desktop_volume.clamp(0.0, 2.0)
            ));
            final_audio_label = Some("[aout]".to_string());
        }
        (None, None) => {}
    }

    if !filter_parts.is_empty() {
        args.push("-filter_complex".into());
        args.push(filter_parts.join(";"));
    }

    if let Some(ref vlabel) = final_video_label {
        let preset = match req.encoder_preset.as_str() {
            "ultrafast" | "superfast" | "veryfast" | "faster" | "fast" | "medium" => {
                req.encoder_preset.as_str()
            }
            _ => "veryfast",
        };
        let br = req.video_bitrate_kbps.clamp(500, 50000);
        args.extend([
            "-map".into(),
            vlabel.clone(),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            preset.to_string(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-b:v".into(),
            format!("{}k", br),
        ]);
    }

    if let Some(ref alabel) = final_audio_label {
        args.extend(["-map".into(), alabel.clone()]);
        if target.to_lowercase().ends_with(".wav") {
            args.extend(["-c:a".into(), "pcm_s16le".into()]);
        } else if target.to_lowercase().ends_with(".flac") {
            args.extend(["-c:a".into(), "flac".into()]);
        } else {
            args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
        }
    }

    if req.mode == "stream_rtmp" {
        args.extend(["-f".into(), "flv".into()]);
    }

    args.push(target.to_string());
    Ok(args)
}

pub fn detect_screen_resolution() -> (u32, u32) {
    if let Ok(out) = Command::new("xdpyinfo").output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if let Some(idx) = line.find("dimensions:") {
                    let rest = line[idx + 11..].trim();
                    if let Some(dim) = rest.split_whitespace().next() {
                        if let Some((ws, hs)) = dim.split_once('x') {
                            if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) {
                                // Cap ultra-wide multi-monitor span to primary 1920x1080 by default unless configured
                                return (w.min(3840), h.min(2160));
                            }
                        }
                    }
                }
            }
        }
    }
    (1920, 1080)
}

pub fn enumerate_obs_devices() -> Vec<ObsDeviceInfo> {
    let mut devices = Vec::new();
    let (sw, sh) = detect_screen_resolution();
    let disp = std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string());
    devices.push(ObsDeviceInfo {
        id: disp.clone(),
        name: format!("Display Capture ({} • {}x{})", disp, sw, sh),
        kind: "display".to_string(),
    });

    if let Ok(out) = Command::new("pactl").args(["list", "short", "sources"]).output() {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 2 {
                    let id = cols[1].trim().to_string();
                    let is_mon = id.ends_with(".monitor");
                    devices.push(ObsDeviceInfo {
                        id: id.clone(),
                        name: if is_mon {
                            format!("Desktop Audio ({})", id)
                        } else {
                            format!("Microphone ({})", id)
                        },
                        kind: if is_mon { "desktop" } else { "mic" }.to_string(),
                    });
                }
            }
        }
    }

    if let Ok(entries) = std::fs::read_dir("/sys/class/video4linux") {
        let mut vids: Vec<(String, String)> = Vec::new();
        for ent in entries.flatten() {
            let fname = ent.file_name().to_string_lossy().to_string();
            let dev_path = format!("/dev/{}", fname);
            if Path::new(&dev_path).exists() {
                let label = std::fs::read_to_string(ent.path().join("name"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|_| fname.clone());
                vids.push((dev_path, label));
            }
        }
        vids.sort_by(|a, b| a.0.cmp(&b.0));
        for (dev_path, label) in vids {
            devices.push(ObsDeviceInfo {
                id: dev_path.clone(),
                name: format!("{} ({})", label, dev_path),
                kind: "webcam".to_string(),
            });
        }
    }

    devices
}

pub fn obs_scenes_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "kaal", "file-explorer") {
        proj.config_dir().join("obs_scenes.json")
    } else {
        PathBuf::from("obs_scenes.json")
    }
}

pub fn default_obs_scenes() -> Vec<ObsScene> {
    vec![
        ObsScene {
            id: "scene_main".into(),
            name: "Screen + Denoised Mic".into(),
            sources: vec![
                ObsSource {
                    id: "src_disp".into(),
                    name: "Display Capture".into(),
                    kind: "display".into(),
                    device_id: std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".into()),
                    visible: true,
                    muted: false,
                    volume: 1.0,
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1080,
                    text_value: String::new(),
                    file_path: String::new(),
                },
                ObsSource {
                    id: "src_mic".into(),
                    name: "Microphone (AI/FFT Denoised)".into(),
                    kind: "mic".into(),
                    device_id: "default".into(),
                    visible: true,
                    muted: false,
                    volume: 1.0,
                    x: 0,
                    y: 0,
                    width: 0,
                    height: 0,
                    text_value: String::new(),
                    file_path: String::new(),
                },
                ObsSource {
                    id: "src_desk".into(),
                    name: "Desktop Audio".into(),
                    kind: "desktop_audio".into(),
                    device_id: String::new(),
                    visible: true,
                    muted: false,
                    volume: 0.85,
                    x: 0,
                    y: 0,
                    width: 0,
                    height: 0,
                    text_value: String::new(),
                    file_path: String::new(),
                },
            ],
        },
        ObsScene {
            id: "scene_pip".into(),
            name: "Tutorial (Screen + Webcam PiP)".into(),
            sources: vec![
                ObsSource {
                    id: "src_disp_2".into(),
                    name: "Display Capture".into(),
                    kind: "display".into(),
                    device_id: std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".into()),
                    visible: true,
                    muted: false,
                    volume: 1.0,
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1080,
                    text_value: String::new(),
                    file_path: String::new(),
                },
                ObsSource {
                    id: "src_cam".into(),
                    name: "Webcam PiP".into(),
                    kind: "webcam".into(),
                    device_id: "/dev/video0".into(),
                    visible: true,
                    muted: false,
                    volume: 1.0,
                    x: 24,
                    y: 24,
                    width: 320,
                    height: 180,
                    text_value: String::new(),
                    file_path: String::new(),
                },
                ObsSource {
                    id: "src_lower".into(),
                    name: "Lower-Third Text".into(),
                    kind: "text".into(),
                    device_id: String::new(),
                    visible: true,
                    muted: false,
                    volume: 1.0,
                    x: 24,
                    y: 24,
                    width: 0,
                    height: 0,
                    text_value: "KaaL Studio Live".into(),
                    file_path: String::new(),
                },
            ],
        },
        ObsScene {
            id: "scene_podcast".into(),
            name: "Podcast / Voiceover (Audacity Mode)".into(),
            sources: vec![ObsSource {
                id: "src_mic_3".into(),
                name: "Studio Mic (Hybrid Noise Cancel)".into(),
                kind: "mic".into(),
                device_id: "default".into(),
                visible: true,
                muted: false,
                volume: 1.0,
                x: 0,
                y: 0,
                width: 0,
                height: 0,
                text_value: String::new(),
                file_path: String::new(),
            }],
        },
    ]
}

pub fn load_obs_scenes() -> Vec<ObsScene> {
    let p = obs_scenes_path();
    if let Ok(raw) = std::fs::read_to_string(&p) {
        if let Ok(scenes) = serde_json::from_str::<Vec<ObsScene>>(&raw) {
            if !scenes.is_empty() {
                return scenes;
            }
        }
    }
    default_obs_scenes()
}

pub fn save_obs_scenes(scenes: &[ObsScene]) -> Result<()> {
    let p = obs_scenes_path();
    let json = serde_json::to_string_pretty(scenes)?;
    crate::utils::write_if_changed(&p, json.as_bytes())?;
    Ok(())
}

pub fn take_obs_screenshot(display_input: &str, dest_path: &Path) -> Result<String> {
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let disp = if display_input.trim().is_empty() {
        std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string())
    } else {
        display_input.trim().to_string()
    };
    let (w, h) = detect_screen_resolution();
    let out = Command::new("ffmpeg")
        .args([
            "-y",
            "-f",
            "x11grab",
            "-video_size",
            &format!("{}x{}", w, h),
            "-i",
            &disp,
            "-frames:v",
            "1",
        ])
        .arg(dest_path)
        .output()
        .context("ffmpeg failed for screenshot")?;
    if out.status.success() {
        Ok(format!("Saved screenshot: {}", dest_path.display()))
    } else {
        Err(anyhow!(
            "Screenshot failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}
