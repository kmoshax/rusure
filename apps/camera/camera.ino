#include "esp_camera.h"
#include "esp_http_server.h"
#include <WiFi.h>

static const char *SSID = "rusure-setup";
static const IPAddress IP(192, 168, 71, 50), GATEWAY(192, 168, 71, 1), MASK(255, 255, 255, 0);
static const uint32_t RECONNECT_EVERY_MS = 10000;

static bool init_camera() {
  const bool psram = psramFound();
  camera_config_t c = {};
  c.pin_pwdn = 32; c.pin_reset = -1; c.pin_xclk = 0; c.pin_sccb_sda = 26; c.pin_sccb_scl = 27;
  c.pin_d7 = 35; c.pin_d6 = 34; c.pin_d5 = 39; c.pin_d4 = 36; c.pin_d3 = 21; c.pin_d2 = 19; c.pin_d1 = 18; c.pin_d0 = 5;
  c.pin_vsync = 25; c.pin_href = 23; c.pin_pclk = 22;
  c.xclk_freq_hz = 20000000; c.ledc_timer = LEDC_TIMER_0; c.ledc_channel = LEDC_CHANNEL_0;
  c.pixel_format = PIXFORMAT_JPEG;
  // 800x600: full 2 MP frames overflow the buffer and come out cut, and the stream crawls
  c.frame_size = psram ? FRAMESIZE_SVGA : FRAMESIZE_VGA;
  c.jpeg_quality = 12;
  c.fb_count = psram ? 2 : 1;
  c.fb_location = psram ? CAMERA_FB_IN_PSRAM : CAMERA_FB_IN_DRAM;
  c.grab_mode = CAMERA_GRAB_LATEST;
  return esp_camera_init(&c) == ESP_OK;
}

static void allow_any_origin(httpd_req_t *r) {
  httpd_resp_set_hdr(r, "Access-Control-Allow-Origin", "*");
}

static esp_err_t capture(httpd_req_t *r) {
  camera_fb_t *fb = esp_camera_fb_get();
  if (!fb) { httpd_resp_send_500(r); return ESP_FAIL; }
  httpd_resp_set_type(r, "image/jpeg");
  allow_any_origin(r);
  esp_err_t e = httpd_resp_send(r, (const char *)fb->buf, fb->len);
  esp_camera_fb_return(fb);
  return e;
}

static esp_err_t stream(httpd_req_t *r) {
  httpd_resp_set_type(r, "multipart/x-mixed-replace;boundary=frame");
  allow_any_origin(r);
  char head[64];
  while (true) {
    camera_fb_t *fb = esp_camera_fb_get();
    if (!fb) return ESP_FAIL;
    int n = snprintf(head, sizeof head, "\r\n--frame\r\nContent-Type: image/jpeg\r\nContent-Length: %u\r\n\r\n", fb->len);
    esp_err_t e = httpd_resp_send_chunk(r, head, n);
    if (e == ESP_OK) e = httpd_resp_send_chunk(r, (const char *)fb->buf, fb->len);
    esp_camera_fb_return(fb);
    if (e != ESP_OK) return e;
  }
}

static void serve(uint16_t port, const char *uri, esp_err_t (*handler)(httpd_req_t *)) {
  httpd_config_t cfg = HTTPD_DEFAULT_CONFIG();
  cfg.server_port = port;
  cfg.ctrl_port = 32768 + port;
  httpd_handle_t server = nullptr;
  if (httpd_start(&server, &cfg) != ESP_OK) return;
  httpd_uri_t route = { .uri = uri, .method = HTTP_GET, .handler = handler, .user_ctx = nullptr };
  httpd_register_uri_handler(server, &route);
}

void setup() {
  Serial.begin(115200);
  if (!init_camera()) { Serial.println("camera init failed"); delay(2000); ESP.restart(); }
  sensor_t *sensor = esp_camera_sensor_get();
  sensor->set_vflip(sensor, 1);  // camera looks down at the paper
  WiFi.mode(WIFI_STA);
  WiFi.setSleep(false);
  WiFi.config(IP, GATEWAY, MASK);
  WiFi.begin(SSID);
  serve(80, "/capture", capture);
  serve(81, "/stream", stream);  // own port so /capture keeps working while streaming
  Serial.println("cam ready");
}

void loop() {
  static uint32_t last_attempt = 0;
  if (WiFi.status() != WL_CONNECTED && millis() - last_attempt > RECONNECT_EVERY_MS) {
    WiFi.reconnect();
    last_attempt = millis();
  }
  delay(200);
}
