import type { Drawing, ServoModel, Style } from "./types";

class Session {
  engineReady = $state(false);
  engineFailed = $state(false);
  robotOnline = $state(false);
  busy = $state(false);
  style = $state<Style>("hatch");
  servo = $state<ServoModel>("sg90");
  compensate = $state(true);
  showTravel = $state(false);
  drawing = $state.raw<Drawing | null>(null);
}

export const session = new Session();
