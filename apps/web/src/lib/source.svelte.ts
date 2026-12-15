import { toast } from "./toasts.svelte";
import type { IconName } from "./icons";
import type { Frame } from "./types";

export type SourceKind = "esp" | "cam" | "file";
export type SourceMedia = HTMLImageElement | HTMLVideoElement;

export interface EmptyState {
  icon: IconName;
  title: string;
  body: string;
  detail?: string;
  actions: [SourceKind, string][];
}

const DEFAULT_CAMERA_URL = "http://192.168.71.50:81/stream";
const WEBCAM_SIZE = { width: 1280, height: 960 };
const MAX_CAPTURE_SIDE = 1600;
const MIN_CAPTURE_HEIGHT = 1000;

const stopTracks = (stream: MediaStream) => stream.getTracks().forEach((t) => t.stop());

class Source {
  kind = $state<SourceKind>("esp");
  cameraUrl = $state(DEFAULT_CAMERA_URL);
  empty = $state<EmptyState | null>(null);
  media = $state.raw<SourceMedia | null>(null);
  streaming = $state(false);
  ready = $state(false);
  filePicker: HTMLInputElement | null = null;
  onPicture: (picture: SourceMedia) => void = () => {};
  private webcamStream: MediaStream | null = null;

  private showEmpty(empty: EmptyState) {
    this.empty = empty;
    this.media = null;
    this.streaming = false;
    this.ready = false;
  }

  private showMedia(media: SourceMedia, streaming: boolean) {
    this.empty = null;
    this.media = media;
    this.streaming = streaming;
  }

  private select(kind: SourceKind) {
    this.kind = kind;
    if (this.webcamStream) stopTracks(this.webcamStream);
    this.webcamStream = null;
  }

  private connectRobotCamera() {
    const url = this.cameraUrl;
    this.showEmpty({ icon: "cam", title: "Connecting to the robot camera…", body: "", detail: url, actions: [] });
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onerror = () => {
      if (this.kind !== "esp") return;
      this.showEmpty({ icon: "off", title: "Robot camera not found", body: "Use your webcam or a picture instead — or drop / paste an image here.",
        actions: [["cam", "Use webcam"], ["file", "Upload image"]] });
    };
    img.onload = () => {
      if (this.kind !== "esp") return;
      this.showMedia(img, true);
      this.ready = true;
    };
    img.src = url;
  }

  private connectWebcam() {
    const uploadOnly: [SourceKind, string][] = [["file", "Upload image"]];
    if (!navigator.mediaDevices) {
      this.showEmpty({ icon: "off", title: "Camera unavailable", body: "This browser can't access cameras here (needs localhost or HTTPS).", actions: uploadOnly });
      return;
    }
    this.showEmpty({ icon: "cam", title: "Waiting for camera permission…", body: "Allow access in your browser's prompt.", actions: [] });
    navigator.mediaDevices.getUserMedia({ video: WEBCAM_SIZE }).then((stream) => {
      if (this.kind !== "cam") { stopTracks(stream); return; }
      this.webcamStream = stream;
      const video = document.createElement("video");
      video.autoplay = true; video.playsInline = true; video.muted = true; video.srcObject = stream;
      video.onloadeddata = () => { this.ready = true; };
      this.showMedia(video, true);
    }).catch(() => this.showEmpty({ icon: "off", title: "Camera unavailable", body: "Permission was denied or no camera was found.", actions: uploadOnly }));
  }

  private chooseFile() {
    if (!(this.media instanceof HTMLImageElement) || this.streaming)
      this.showEmpty({ icon: "image", title: "Drop an image here", body: "or paste one with Ctrl+V", actions: [["file", "Browse files…"]] });
    this.filePicker?.click();
  }

  set(kind: SourceKind) {
    this.select(kind);
    if (kind === "esp") this.connectRobotCamera();
    else if (kind === "cam") this.connectWebcam();
    else this.chooseFile();
  }

  act(action: SourceKind) {
    if (action === "file") this.filePicker?.click();
    else this.set(action);
  }

  private showPicture(url: string, onLoaded: (img: HTMLImageElement) => void) {
    this.select("file");
    const img = new Image();
    img.onload = () => {
      this.showMedia(img, false);
      this.ready = true;
      onLoaded(img);
    };
    img.src = url;
    return img;
  }

  loadFile(file: File | undefined) {
    if (!file || !file.type.startsWith("image/")) { toast("That file isn't an image.", true); return; }
    this.showPicture(URL.createObjectURL(file), this.onPicture).onerror = () => toast("Couldn't read that image.", true);
  }

  loadUrl(url: string, onLoaded: (img: HTMLImageElement) => void) {
    this.showPicture(url, onLoaded);
  }
}

export const source = new Source();

export function captureFrame(element: SourceMedia): Frame | null {
  const width = element instanceof HTMLVideoElement ? element.videoWidth : element.naturalWidth;
  const height = element instanceof HTMLVideoElement ? element.videoHeight : element.naturalHeight;
  const shrink = Math.min(1, MAX_CAPTURE_SIDE / Math.max(width, height)), enlarge = Math.max(1, MIN_CAPTURE_HEIGHT / height);
  const scale = height * shrink < MIN_CAPTURE_HEIGHT ? enlarge : shrink;
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(width * scale); canvas.height = Math.round(height * scale);
  const context = canvas.getContext("2d")!;
  context.drawImage(element, 0, 0, canvas.width, canvas.height);
  try {
    return { rgba: context.getImageData(0, 0, canvas.width, canvas.height).data, w: canvas.width, h: canvas.height };
  } catch {
    toast("The camera stream blocks pixel access (CORS). Enable CORS on the ESP32-CAM.", true);
    return null;
  }
}
