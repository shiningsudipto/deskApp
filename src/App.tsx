import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  const [brightness, setBrightness] = useState<number>(100);
  const [battery, setBattery] = useState<any>(null);
  const [ram, setRam] = useState<any>(null);
  const [audioSessions, setAudioSessions] = useState<any[]>([]);

  useEffect(() => {
    refreshData();
    const interval = setInterval(refreshData, 5000);
    return () => clearInterval(interval);
  }, []);

  const refreshData = async () => {
    try {
      const b: any = await invoke("get_brightness");
      setBrightness(b.current);
    } catch (e) {
      console.error("Brightness err:", e);
    }

    try {
      const bat: any = await invoke("get_battery_info");
      setBattery(bat);
    } catch (e) {
      console.error("Battery err:", e);
    }

    try {
      const r: any = await invoke("get_ram_info");
      setRam(r);
    } catch (e) {
      console.error("RAM err:", e);
    }

    try {
      const audio: any = await invoke("get_audio_sessions");
      setAudioSessions(audio);
    } catch (e) {
      console.error("Audio err:", e);
    }
  };

  const handleBrightnessChange = async (val: number) => {
    setBrightness(val);
    try {
      await invoke("set_brightness", { level: val });
    } catch (e) {
      console.error("Set brightness err:", e);
    }
  };

  const handleAudioVolumeChange = async (processId: number, vol: number) => {
    setAudioSessions((prev) =>
      prev.map((a) => (a.processId === processId ? { ...a, volume: vol } : a)),
    );
    try {
      await invoke("set_audio_volume", { processId, volume: vol });
    } catch (e) {
      console.error("Set audio err:", e);
    }
  };

  return (
    <div className="min-h-screen bg-neutral-900 text-white p-6 font-sans">
      <header className="mb-8 border-b border-neutral-800 pb-4">
        <h1 className="text-3xl font-bold bg-gradient-to-r from-blue-400 to-purple-500 bg-clip-text text-transparent">
          DeskApp Center
        </h1>
        <p className="text-neutral-400 text-sm mt-1">
          System Control Dashboard
        </p>
      </header>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        {/* Memory & Battery Info */}
        <section className="bg-neutral-800/50 backdrop-blur rounded-2xl p-5 border border-neutral-700/50 shadow-xl">
          <h2 className="text-xl font-semibold mb-4 text-neutral-200">
            System Health
          </h2>

          {battery ? (
            <div className="mb-4">
              <div className="flex justify-between items-center mb-2">
                <span className="text-neutral-400">Battery</span>
                <span className="font-mono text-green-400">
                  {battery.percentage}% {battery.isCharging && "🔌"}
                </span>
              </div>
              <div className="w-full bg-neutral-700 rounded-full h-2">
                <div
                  className="bg-green-500 h-2 rounded-full"
                  style={{ width: `${Math.min(100, battery.percentage)}%` }}
                ></div>
              </div>
            </div>
          ) : (
            <div className="text-neutral-500 text-sm mb-4">
              Battery not detected
            </div>
          )}

          {ram ? (
            <div>
              <div className="flex justify-between items-center mb-2">
                <span className="text-neutral-400">Memory Usage</span>
                <span className="font-mono text-purple-400">
                  {(ram.usedMemory / 1024 / 1024 / 1024).toFixed(1)} /{" "}
                  {(ram.totalMemory / 1024 / 1024 / 1024).toFixed(1)} GB
                </span>
              </div>
              <div className="w-full bg-neutral-700 rounded-full h-2">
                <div
                  className="bg-purple-500 h-2 rounded-full transition-all duration-500"
                  style={{
                    width: `${(ram.usedMemory / ram.totalMemory) * 100}%`,
                  }}
                ></div>
              </div>
            </div>
          ) : (
            <div className="text-neutral-500 text-sm">Loading RAM info...</div>
          )}
        </section>

        {/* Display Control */}
        <section className="bg-neutral-800/50 backdrop-blur rounded-2xl p-5 border border-neutral-700/50 shadow-xl">
          <h2 className="text-xl font-semibold mb-4 text-neutral-200">
            Display
          </h2>
          <div className="flex flex-col gap-2">
            <div className="flex justify-between items-center">
              <span className="text-neutral-400">Brightness</span>
              <span className="font-mono text-blue-400">{brightness}%</span>
            </div>
            <input
              type="range"
              min="0"
              max="100"
              value={brightness}
              onChange={(e) => handleBrightnessChange(Number(e.target.value))}
              className="w-full h-2 bg-neutral-700 rounded-lg appearance-none cursor-pointer accent-blue-500"
            />
          </div>
        </section>

        {/* Per-App Audio */}
        <section className="bg-neutral-800/50 backdrop-blur rounded-2xl p-5 border border-neutral-700/50 shadow-xl md:col-span-2">
          <h2 className="text-xl font-semibold mb-4 text-neutral-200">
            Volume Mixer
          </h2>
          {audioSessions.length === 0 ? (
            <div className="text-neutral-500 text-sm text-center py-4">
              No active audio sessions found.
            </div>
          ) : (
            <div className="flex flex-col gap-4">
              {audioSessions.map((session) => (
                <div
                  key={session.processId}
                  className="flex items-center gap-4 bg-neutral-800 p-3 rounded-xl border border-neutral-700"
                >
                  <div
                    className="w-32 truncate font-medium text-neutral-300"
                    title={session.name}
                  >
                    {session.name}
                  </div>
                  <input
                    type="range"
                    min="0"
                    max="100"
                    value={Math.round(session.volume * 100)}
                    onChange={(e) =>
                      handleAudioVolumeChange(
                        session.processId,
                        Number(e.target.value) / 100,
                      )
                    }
                    className="flex-1 h-2 bg-neutral-700 rounded-lg appearance-none cursor-pointer accent-pink-500"
                  />
                  <div className="w-12 text-right font-mono text-sm text-neutral-400">
                    {Math.round(session.volume * 100)}%
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

export default App;
