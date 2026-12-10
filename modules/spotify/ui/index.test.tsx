import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import SpotifyView from "./index.tsx";

const REDIRECT = "http://127.0.0.1:43821/callback";

const PLAYING = {
  active: true,
  isPlaying: true,
  progressMs: 2205,
  device: { id: "d1", name: "MY-PC", kind: "Computer", isActive: true, volumePercent: 50 },
  track: {
    uri: "spotify:track:t1",
    name: "Track A",
    artists: "Artist A, Artist B",
    albumName: "Album A",
    imageUrl: "https://i.scdn.co/image/album-a-300",
    durationMs: 180000,
  },
  contextUri: "spotify:playlist:p1",
};

const IDLE = {
  active: false,
  isPlaying: false,
  progressMs: 0,
  device: null,
  track: null,
  contextUri: "",
};

interface Options {
  connection?: string;
  configured?: boolean;
  player?: unknown;
  activities?: unknown[];
  fail?: Record<string, { code: string; message: string }>;
}

function backend(options: Options = {}) {
  let connection = options.connection ?? "connected";
  let activities = options.activities ?? [];
  return vi.fn(async (command: string, args?: Record<string, unknown>) => {
    const failure = options.fail?.[command];
    if (failure !== undefined) {
      throw failure;
    }
    const status = () => ({
      configured: options.configured ?? true,
      connection,
      redirectUri: REDIRECT,
      autoplay: true,
    });
    switch (command) {
      case "status":
        return status();
      case "connect":
        connection = "connected";
        return status();
      case "disconnect":
        connection = "disconnected";
        return status();
      case "profile":
        return { id: "user-1", displayName: "Someone", product: "premium" };
      case "player":
        return options.player ?? PLAYING;
      case "playlists":
        return {
          items: [
            {
              id: "p1",
              uri: "spotify:playlist:p1",
              name: "Focus",
              ownerName: "Someone",
              imageUrl: "",
            },
            {
              id: "p2",
              uri: "spotify:playlist:p2",
              name: "Cosmic",
              ownerName: "Someone",
              imageUrl: "",
            },
          ],
          total: 2,
          offset: 0,
          limit: 20,
          hasNext: false,
        };
      case "activity_playlists":
        return activities;
      case "set_activity_playlist":
        activities = [{ activity: args?.["activity"], uri: args?.["uri"], name: args?.["name"] }];
        return activities[0];
      case "play":
      case "pause":
      case "next":
      case "previous":
      case "play_here":
      case "clear_activity_playlist":
        return null;
      default:
        throw new Error(command);
    }
  });
}

function show(invoke: ReturnType<typeof backend>, locale: "en" | "es" = "en") {
  return render(
    <SpotifyView
      invoke={invoke as never}
      channel={vi.fn() as never}
      locale={locale}
      summoned={0}
    />,
  );
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("Spotify", () => {
  it("shows the setup steps with the exact redirect URI and keeps Connect off without a Client ID", async () => {
    const invoke = backend({ connection: "disconnected", configured: false });
    show(invoke);
    expect(await screen.findByText(REDIRECT)).toBeTruthy();
    expect(screen.getByText("Paste your Client ID in Settings to begin")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Connect" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("connects and then shows the account", async () => {
    const invoke = backend({ connection: "disconnected" });
    show(invoke);
    const connect = await screen.findByRole("button", { name: "Connect" });
    await waitFor(() => expect((connect as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(connect);
    expect(await screen.findByText("Connected as Someone")).toBeTruthy();
    expect(invoke).toHaveBeenCalledWith("connect");
    expect(screen.getByRole("button", { name: "Disconnect" })).toBeTruthy();
  });

  it("shows the track, the device and pauses what plays", async () => {
    const invoke = backend();
    show(invoke);
    expect(await screen.findByText("Track A")).toBeTruthy();
    expect(screen.getByText("Artist A, Artist B")).toBeTruthy();
    expect(screen.getByText("Playing on MY-PC")).toBeTruthy();
    const cover = screen.getByRole("img", { name: "Album A cover" });
    expect(cover.getAttribute("src")).toBe("https://i.scdn.co/image/album-a-300");
    expect(screen.queryByText(/Album art is not shown/)).toBe(null);
    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("pause"));
    fireEvent.click(screen.getByRole("button", { name: "Next" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("next"));
  });

  it("only shows covers served by Spotify's image host", async () => {
    const invoke = backend({
      player: { ...PLAYING, track: { ...PLAYING.track, imageUrl: "https://evil.example/a.jpg" } },
    });
    show(invoke);
    expect(await screen.findByText("Track A")).toBeTruthy();
    expect(screen.queryByRole("img")).toBe(null);
  });

  it("offers to play here when no device is active", async () => {
    const invoke = backend({ player: IDLE });
    show(invoke);
    expect(await screen.findByText("Open Spotify on this PC")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Next" }) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Play here" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("play_here"));
  });

  it("explains a failure in the user's language", async () => {
    const invoke = backend({
      fail: { play: { code: "premium_required", message: "Premium required" } },
      player: { ...PLAYING, isPlaying: false },
    });
    show(invoke, "es");
    fireEvent.click(await screen.findByRole("button", { name: "Reproducir" }));
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Se necesita Spotify Premium para controlar la reproducción",
    );
  });

  it("chooses and clears the playlist of an activity", async () => {
    const invoke = backend({ activities: [{ activity: "Deep work", uri: null, name: null }] });
    show(invoke);
    const select = await screen.findByRole("combobox", { name: "Playlist for Deep work" });
    await waitFor(() => expect(select.hasAttribute("disabled")).toBe(false));
    fireEvent.click(select);
    fireEvent.click(await screen.findByRole("option", { name: "Cosmic" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("set_activity_playlist", {
        activity: "Deep work",
        uri: "spotify:playlist:p2",
        name: "Cosmic",
      }),
    );
    expect(await screen.findByText("Cosmic", { selector: "span" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Clear Deep work" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("clear_activity_playlist", { activity: "Deep work" }),
    );
  });

  it("enters a full viewport focus mode and leaves it with Esc", async () => {
    const requestFullscreen = vi.fn(async () => undefined);
    Object.defineProperty(document.documentElement, "requestFullscreen", {
      configurable: true,
      value: requestFullscreen,
    });
    const invoke = backend();
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Focus mode" }));
    const dialog = screen.getByRole("dialog");
    expect(dialog.className).toContain("fixed inset-0");
    expect(dialog.textContent).toContain("Track A");
    expect(within(dialog).getByRole("img", { name: "Album A cover" })).toBeTruthy();
    expect(requestFullscreen).toHaveBeenCalled();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBe(null);
  });

  it("writes in Spanish", async () => {
    const invoke = backend({ connection: "disconnected", configured: false });
    show(invoke, "es");
    expect(await screen.findByText("Pega tu Client ID en Ajustes para empezar")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Conectar" })).toBeTruthy();
  });
});
