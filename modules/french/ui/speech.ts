export interface Speaker {
  readonly available: boolean;
  readonly speak: (text: string, rate: number) => void;
  readonly stop: () => void;
}

function synthesis(): SpeechSynthesis | null {
  return typeof globalThis.speechSynthesis === "undefined" ||
    typeof globalThis.SpeechSynthesisUtterance === "undefined"
    ? null
    : globalThis.speechSynthesis;
}

export function frenchVoice(
  voices: readonly SpeechSynthesisVoice[],
  variant: string,
): SpeechSynthesisVoice | null {
  const lower = variant.toLowerCase();
  const exact = voices.filter((voice) => voice.lang.replace("_", "-").toLowerCase() === lower);
  const french = voices.filter((voice) => voice.lang.toLowerCase().startsWith("fr"));
  const local = (list: readonly SpeechSynthesisVoice[]) =>
    list.find((voice) => voice.localService) ?? list[0];
  return local(exact) ?? local(french) ?? null;
}

export function speaker(variant: string): Speaker {
  const speech = synthesis();
  if (speech === null) {
    return { available: false, speak: () => undefined, stop: () => undefined };
  }
  return {
    available: true,
    speak: (text, rate) => {
      speech.cancel();
      const utterance = new SpeechSynthesisUtterance(text);
      utterance.lang = variant;
      utterance.rate = rate;
      const voice = frenchVoice(speech.getVoices(), variant);
      if (voice !== null) {
        utterance.voice = voice;
      }
      speech.speak(utterance);
    },
    stop: () => speech.cancel(),
  };
}
