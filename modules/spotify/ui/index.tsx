import type { Locale, ModuleViewProps } from "@tidelog-cadence/module-api";
import { Button, Card, Label, Select } from "@tidelog-cadence/ui-kit";
import { useCallback, useEffect, useId, useState } from "react";

type Connection = "disconnected" | "connected" | "needs_reconsent";

interface Status {
  readonly configured: boolean;
  readonly connection: Connection;
  readonly redirectUri: string;
  readonly autoplay: boolean;
}

interface Device {
  readonly id: string;
  readonly name: string;
  readonly kind: string;
  readonly isActive: boolean;
  readonly volumePercent: number;
}

interface Track {
  readonly uri: string;
  readonly name: string;
  readonly artists: string;
  readonly albumName: string;
  readonly imageUrl: string;
  readonly durationMs: number;
}

interface PlayerState {
  readonly active: boolean;
  readonly isPlaying: boolean;
  readonly progressMs: number;
  readonly device: Device | null;
  readonly track: Track | null;
  readonly contextUri: string;
}

interface Profile {
  readonly id: string;
  readonly displayName: string;
  readonly product: string | null;
}

interface Playlist {
  readonly id: string;
  readonly uri: string;
  readonly name: string;
  readonly ownerName: string;
  readonly imageUrl: string;
}

interface PlaylistPage {
  readonly items: readonly Playlist[];
  readonly total: number;
  readonly offset: number;
  readonly limit: number;
  readonly hasNext: boolean;
}

interface ActivityPlaylist {
  readonly activity: string;
  readonly uri: string | null;
  readonly name: string | null;
}

interface Failure {
  readonly code: string;
  readonly message: string;
}

const POLL_MS = 3000;

interface Text {
  title: string;
  setup: string;
  steps: readonly string[];
  redirect: string;
  copy: string;
  copied: string;
  connect: string;
  connecting: string;
  disconnect: string;
  reconnect: string;
  notConfigured: string;
  notConnected: string;
  connectedAs: (name: string) => string;
  connected: string;
  premiumWarning: string;
  nowPlaying: string;
  nothingPlaying: string;
  openSpotify: string;
  playingOn: (device: string) => string;
  pausedOn: (device: string) => string;
  playHere: string;
  previous: string;
  play: string;
  pause: string;
  next: string;
  cover: (album: string) => string;
  focus: string;
  leaveFocus: string;
  escHint: string;
  activities: string;
  autoplayOn: string;
  autoplayOff: string;
  noActivities: string;
  none: string;
  choose: (activity: string) => string;
  pick: string;
  clear: string;
  more: string;
  errors: Record<string, string>;
  error: (message: string) => string;
}

const TEXT: Record<Locale, Text> = {
  en: {
    title: "Spotify",
    setup: "Setup",
    steps: [
      "1. Create an app at developer.spotify.com and select the Web API.",
      "2. Add exactly this redirect URI to the app:",
      "3. Paste the app's Client ID in Settings, Modules, Spotify. No client secret is needed.",
      "4. Connect and log in. Spotify Premium is required to control playback.",
      "5. Development Mode apps allow up to five users; each user registers their own app.",
    ],
    redirect: "Redirect URI",
    copy: "Copy",
    copied: "Copied",
    connect: "Connect",
    connecting: "Connecting",
    disconnect: "Disconnect",
    reconnect: "Reconnect to update permissions",
    notConfigured: "Paste your Client ID in Settings to begin",
    notConnected: "Not connected",
    connectedAs: (name) => `Connected as ${name}`,
    connected: "Connected",
    premiumWarning: "Spotify Premium is required to control playback",
    nowPlaying: "Now playing",
    nothingPlaying: "Nothing playing",
    openSpotify: "Open Spotify on this PC",
    playingOn: (device) => `Playing on ${device}`,
    pausedOn: (device) => `Paused on ${device}`,
    playHere: "Play here",
    previous: "Prev",
    play: "Play",
    pause: "Pause",
    next: "Next",
    cover: (album) => `${album} cover`,
    focus: "Focus mode",
    leaveFocus: "Leave focus mode",
    escHint: "Esc to leave",
    activities: "Default playlist per activity",
    autoplayOn: "The activity's playlist starts when its block starts. Change it in Settings.",
    autoplayOff: "Playlists do not start on their own. Turn it on in Settings.",
    noActivities: "Activities appear here after their first block starts.",
    none: "None",
    choose: (activity) => `Playlist for ${activity}`,
    pick: "Choose a playlist",
    clear: "Clear",
    more: "Load more playlists",
    errors: {
      not_configured: "Paste the Client ID of your Spotify app in Settings first",
      not_connected: "Spotify is not connected",
      no_active_device: "Open Spotify on this PC",
      premium_required: "Spotify Premium is required to control playback",
      unauthorized: "Spotify signed you out. Connect again.",
      rate_limited: "Spotify asked to slow down",
      forbidden: "Spotify refused that command",
      port_busy: "Port 43821 is in use by another program. Close it and try again.",
      login_timeout: "The login took too long. Try again.",
      state_mismatch: "The answer from Spotify did not match this login. Try again.",
      denied: "Spotify did not allow the login",
      token_refused: "Spotify refused the login. Check the Client ID and the redirect URI.",
      unreachable: "Spotify is unreachable right now",
      keychain: "Could not use the system keychain",
    },
    error: (message) => `Spotify error: ${message}`,
  },
  es: {
    title: "Spotify",
    setup: "Configuración",
    steps: [
      "1. Crea una app en developer.spotify.com y elige la Web API.",
      "2. Agrega exactamente esta URI de redirección a la app:",
      "3. Pega el Client ID de la app en Ajustes, Módulos, Spotify. No hace falta el client secret.",
      "4. Conecta e inicia sesión. Se necesita Spotify Premium para controlar la reproducción.",
      "5. Las apps en modo de desarrollo admiten hasta cinco usuarios; cada usuario registra su propia app.",
    ],
    redirect: "URI de redirección",
    copy: "Copiar",
    copied: "Copiada",
    connect: "Conectar",
    connecting: "Conectando",
    disconnect: "Desconectar",
    reconnect: "Reconectar para actualizar permisos",
    notConfigured: "Pega tu Client ID en Ajustes para empezar",
    notConnected: "Sin conectar",
    connectedAs: (name) => `Conectado como ${name}`,
    connected: "Conectado",
    premiumWarning: "Se necesita Spotify Premium para controlar la reproducción",
    nowPlaying: "Sonando ahora",
    nothingPlaying: "No suena nada",
    openSpotify: "Abre Spotify en esta PC",
    playingOn: (device) => `Sonando en ${device}`,
    pausedOn: (device) => `En pausa en ${device}`,
    playHere: "Reproducir aquí",
    previous: "Anterior",
    play: "Reproducir",
    pause: "Pausa",
    next: "Siguiente",
    cover: (album) => `Portada de ${album}`,
    focus: "Modo enfoque",
    leaveFocus: "Salir del modo enfoque",
    escHint: "Esc para salir",
    activities: "Playlist por actividad",
    autoplayOn:
      "La playlist de la actividad empieza cuando empieza su bloque. Cámbialo en Ajustes.",
    autoplayOff: "Las playlists no empiezan solas. Actívalo en Ajustes.",
    noActivities: "Las actividades aparecen aquí cuando empieza su primer bloque.",
    none: "Ninguna",
    choose: (activity) => `Playlist para ${activity}`,
    pick: "Elige una playlist",
    clear: "Quitar",
    more: "Cargar más playlists",
    errors: {
      not_configured: "Primero pega en Ajustes el Client ID de tu app de Spotify",
      not_connected: "Spotify no está conectado",
      no_active_device: "Abre Spotify en esta PC",
      premium_required: "Se necesita Spotify Premium para controlar la reproducción",
      unauthorized: "Spotify cerró tu sesión. Conecta de nuevo.",
      rate_limited: "Spotify pidió ir más despacio",
      forbidden: "Spotify rechazó ese comando",
      port_busy: "Otro programa usa el puerto 43821. Ciérralo e intenta de nuevo.",
      login_timeout: "El inicio de sesión tardó demasiado. Intenta de nuevo.",
      state_mismatch:
        "La respuesta de Spotify no coincide con este inicio de sesión. Intenta de nuevo.",
      denied: "Spotify no permitió el inicio de sesión",
      token_refused:
        "Spotify rechazó el inicio de sesión. Revisa el Client ID y la URI de redirección.",
      unreachable: "Spotify no responde ahora",
      keychain: "No se pudo usar el llavero del sistema",
    },
    error: (message) => `Error de Spotify: ${message}`,
  },
};

function failure(error: unknown): Failure {
  if (typeof error === "object" && error !== null && "code" in error) {
    const { code, message } = error as { code: unknown; message?: unknown };
    return { code: String(code), message: String(message ?? "") };
  }
  return { code: "other", message: String(error) };
}

function explain(text: Text, problem: Failure): string {
  return text.errors[problem.code] ?? text.error(problem.message);
}

interface ControlsProps {
  readonly text: Text;
  readonly player: PlayerState | null;
  readonly size: "touch" | "large";
  readonly act: (command: string) => void;
}

function Controls({ text, player, size, act }: ControlsProps) {
  const active = player?.active === true && player.device !== null;
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button size={size} disabled={!active} onClick={() => act("previous")}>
        {text.previous}
      </Button>
      {player?.isPlaying === true ? (
        <Button size={size} kind="primary" onClick={() => act("pause")}>
          {text.pause}
        </Button>
      ) : (
        <Button size={size} kind="primary" onClick={() => act("play")}>
          {text.play}
        </Button>
      )}
      <Button size={size} disabled={!active} onClick={() => act("next")}>
        {text.next}
      </Button>
      {active ? null : (
        <Button size={size} kind="outline" onClick={() => act("play_here")}>
          {text.playHere}
        </Button>
      )}
    </div>
  );
}

const COVER_HOST = "https://i.scdn.co/";

function Cover({
  text,
  track,
  size,
}: {
  readonly text: Text;
  readonly track: Track | null | undefined;
  readonly size: "card" | "focus";
}) {
  if (track === null || track === undefined || !track.imageUrl.startsWith(COVER_HOST)) {
    return null;
  }
  return (
    <img
      src={track.imageUrl}
      alt={text.cover(track.albumName)}
      className={`${size === "focus" ? "size-80" : "size-40"} rounded-base border border-line object-cover`}
    />
  );
}

function deviceLine(text: Text, player: PlayerState | null): string {
  if (player?.active !== true || player.device === null) {
    return text.openSpotify;
  }
  return player.isPlaying ? text.playingOn(player.device.name) : text.pausedOn(player.device.name);
}

interface FocusProps {
  readonly text: Text;
  readonly player: PlayerState | null;
  readonly act: (command: string) => void;
  readonly leave: () => void;
}

function FocusMode({ text, player, act, leave }: FocusProps) {
  const titleId = useId();
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        leave();
      }
    };
    const onFullscreen = () => {
      if (document.fullscreenElement === null) {
        leave();
      }
    };
    window.addEventListener("keydown", onKey);
    document.addEventListener("fullscreenchange", onFullscreen);
    return () => {
      window.removeEventListener("keydown", onKey);
      document.removeEventListener("fullscreenchange", onFullscreen);
    };
  }, [leave]);
  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      className="fixed inset-0 z-50 flex flex-col items-center justify-center gap-8 bg-bg p-12 text-center text-text"
    >
      <Label>{text.nowPlaying}</Label>
      <Cover text={text} track={player?.track} size="focus" />
      <h2 id={titleId} className="m-0 font-display text-display tracking-display text-text">
        {player?.track?.name ?? text.nothingPlaying}
      </h2>
      <p className="m-0 font-body text-title text-text-soft">{player?.track?.artists ?? ""}</p>
      <p className="m-0 font-body text-body text-text-muted">{deviceLine(text, player)}</p>
      <Controls text={text} player={player} size="large" act={act} />
      <Button kind="outline" onClick={leave}>
        {text.leaveFocus}
      </Button>
      <Label>{text.escHint}</Label>
    </div>
  );
}

export default function SpotifyView({ invoke, locale }: ModuleViewProps) {
  const text = TEXT[locale];
  const [status, setStatus] = useState<Status | null>(null);
  const [profile, setProfile] = useState<Profile | null>(null);
  const [player, setPlayer] = useState<PlayerState | null>(null);
  const [activities, setActivities] = useState<readonly ActivityPlaylist[]>([]);
  const [playlists, setPlaylists] = useState<readonly Playlist[]>([]);
  const [hasMore, setHasMore] = useState(false);
  const [problem, setProblem] = useState<Failure | null>(null);
  const [connecting, setConnecting] = useState(false);
  const [copied, setCopied] = useState(false);
  const [focus, setFocus] = useState(false);
  const connected = status !== null && status.connection !== "disconnected";

  const attempt = useCallback(
    async <T,>(run: () => Promise<T>, clears = true): Promise<T | null> => {
      try {
        const result = await run();
        if (clears) {
          setProblem(null);
        }
        return result;
      } catch (error) {
        setProblem(failure(error));
        return null;
      }
    },
    [],
  );

  const refreshPlayer = useCallback(async () => {
    const state = await attempt(() => invoke<PlayerState>("player"), false);
    if (state !== null) {
      setPlayer(state);
    }
  }, [attempt, invoke]);

  const loadPlaylists = useCallback(
    async (offset: number) => {
      const page = await attempt(() => invoke<PlaylistPage>("playlists", { offset }));
      if (page !== null) {
        setPlaylists((known) => (offset === 0 ? page.items : [...known, ...page.items]));
        setHasMore(page.hasNext && page.items.length > 0);
      }
    },
    [attempt, invoke],
  );

  const loadActivities = useCallback(async () => {
    const rows = await attempt(() => invoke<ActivityPlaylist[]>("activity_playlists"));
    if (rows !== null) {
      setActivities(rows);
    }
  }, [attempt, invoke]);

  const loadStatus = useCallback(async () => {
    const next = await attempt(() => invoke<Status>("status"));
    if (next !== null) {
      setStatus(next);
    }
    await loadActivities();
  }, [attempt, invoke, loadActivities]);

  useEffect(() => {
    void loadStatus();
  }, [loadStatus]);

  useEffect(() => {
    if (!connected) {
      setProfile(null);
      setPlayer(null);
      setPlaylists([]);
      return;
    }
    void (async () => {
      const found = await attempt(() => invoke<Profile>("profile"));
      setProfile(found);
      await refreshPlayer();
      await loadPlaylists(0);
    })();
    const timer = window.setInterval(() => void refreshPlayer(), POLL_MS);
    return () => window.clearInterval(timer);
  }, [connected, attempt, invoke, refreshPlayer, loadPlaylists]);

  const connect = async () => {
    setConnecting(true);
    const next = await attempt(() => invoke<Status>("connect"));
    setConnecting(false);
    if (next !== null) {
      setStatus(next);
    }
  };

  const disconnect = async () => {
    const next = await attempt(() => invoke<Status>("disconnect"));
    if (next !== null) {
      setStatus(next);
    }
  };

  const act = (command: string) => {
    void (async () => {
      await attempt(() => invoke(command));
      await refreshPlayer();
    })();
  };

  const choose = async (activity: string, uri: string) => {
    const playlist = playlists.find((item) => item.uri === uri);
    if (playlist === undefined) {
      return;
    }
    await attempt(() =>
      invoke("set_activity_playlist", { activity, uri: playlist.uri, name: playlist.name }),
    );
    await loadActivities();
  };

  const clear = async (activity: string) => {
    await attempt(() => invoke("clear_activity_playlist", { activity }));
    await loadActivities();
  };

  const copy = async () => {
    if (status === null) {
      return;
    }
    await navigator.clipboard?.writeText(status.redirectUri);
    setCopied(true);
  };

  const enterFocus = () => {
    setFocus(true);
    void document.documentElement.requestFullscreen?.().catch(() => undefined);
  };

  const leaveFocus = useCallback(() => {
    setFocus(false);
    if (document.fullscreenElement) {
      void document.exitFullscreen?.().catch(() => undefined);
    }
  }, []);

  const statusLine =
    status === null
      ? ""
      : !status.configured && !connected
        ? text.notConfigured
        : !connected
          ? text.notConnected
          : profile !== null && profile.displayName !== ""
            ? text.connectedAs(profile.displayName)
            : text.connected;

  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-start gap-6 overflow-y-auto">
      <div className="flex flex-col gap-6">
        <Card title={text.setup}>
          <ol className="m-0 flex list-none flex-col gap-2 p-0 font-body text-body text-text">
            {text.steps.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
          <div className="flex items-center gap-3">
            <Label>{text.redirect}</Label>
            <code className="rounded-base bg-surface-muted px-3 py-2 font-mono text-body text-text">
              {status?.redirectUri ?? ""}
            </code>
            <Button kind="outline" onClick={() => void copy()}>
              {copied ? text.copied : text.copy}
            </Button>
          </div>
          <p className="m-0 font-body text-body text-text">{statusLine}</p>
          {profile?.product !== null &&
          profile?.product !== undefined &&
          profile.product !== "premium" ? (
            <p className="m-0 font-body text-body text-alert">{text.premiumWarning}</p>
          ) : null}
          {problem === null ? null : (
            <p role="alert" className="m-0 font-body text-label text-alert">
              {explain(text, problem)}
            </p>
          )}
          <div className="flex flex-wrap items-center gap-3">
            {connected ? (
              <Button kind="outline" onClick={() => void disconnect()}>
                {text.disconnect}
              </Button>
            ) : (
              <Button
                kind="primary"
                disabled={status?.configured !== true || connecting}
                onClick={() => void connect()}
              >
                {connecting ? text.connecting : text.connect}
              </Button>
            )}
            {status?.connection === "needs_reconsent" ? (
              <Button kind="primary" onClick={() => void connect()}>
                {text.reconnect}
              </Button>
            ) : null}
          </div>
        </Card>
        {connected ? (
          <Card title={text.nowPlaying}>
            <Cover text={text} track={player?.track} size="card" />
            <p className="m-0 font-display text-title tracking-display text-text">
              {player?.track?.name ?? text.nothingPlaying}
            </p>
            <p className="m-0 font-body text-body text-text-soft">{player?.track?.artists ?? ""}</p>
            <p className="m-0 font-body text-body text-text-muted">{deviceLine(text, player)}</p>
            <Controls text={text} player={player} size="touch" act={act} />
            <Button kind="outline" onClick={enterFocus}>
              {text.focus}
            </Button>
          </Card>
        ) : null}
      </div>
      <Card title={text.activities}>
        <p className="m-0 font-body text-body text-text-soft">
          {status?.autoplay === true ? text.autoplayOn : text.autoplayOff}
        </p>
        {activities.length === 0 ? (
          <Label>{text.noActivities}</Label>
        ) : (
          <ul className="m-0 flex list-none flex-col gap-3 p-0">
            {activities.map((row) => (
              <li key={row.activity} className="flex flex-wrap items-center gap-3">
                <span className="min-w-32 font-display text-heading uppercase tracking-display text-text">
                  {row.activity}
                </span>
                <span className="font-body text-body text-text-muted">{row.name ?? text.none}</span>
                <Select
                  aria-label={text.choose(row.activity)}
                  disabled={!connected || playlists.length === 0}
                  value={null}
                  placeholder={text.pick}
                  options={playlists.map((playlist) => ({
                    value: playlist.uri,
                    label: playlist.name,
                  }))}
                  onChange={(uri) => void choose(row.activity, uri)}
                  className="ml-auto w-64"
                />
                <Button
                  kind="outline"
                  disabled={row.uri === null}
                  aria-label={`${text.clear} ${row.activity}`}
                  onClick={() => void clear(row.activity)}
                >
                  {text.clear}
                </Button>
              </li>
            ))}
          </ul>
        )}
        {hasMore ? (
          <Button kind="outline" onClick={() => void loadPlaylists(playlists.length)}>
            {text.more}
          </Button>
        ) : null}
      </Card>
      {focus ? <FocusMode text={text} player={player} act={act} leave={leaveFocus} /> : null}
    </div>
  );
}
