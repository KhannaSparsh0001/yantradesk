import fs from "node:fs";
import http from "node:http";
import makeWASocket, {
  Browsers,
  DisconnectReason,
  downloadMediaMessage,
  fetchLatestBaileysVersion,
  fetchLatestWaWebVersion,
  useMultiFileAuthState,
} from "@whiskeysockets/baileys";
import pino from "pino";
import qrcode from "qrcode-terminal";

const RUST_INBOUND_URL =
  process.env.RUST_INBOUND_URL || "http://127.0.0.1:8080/whatsapp/inbound";
const BRIDGE_PORT = Number(process.env.BRIDGE_PORT || 3001);
const BRIDGE_SECRET = process.env.WHATSAPP_BRIDGE_SECRET || "";

let sock = null;
let bridgeConnected = false;
let latestQr = null;
const phoneToJid = new Map();

async function getWaVersion() {
  try {
    const res = await fetchLatestWaWebVersion({});
    if (res?.version) {
      console.log(`Using live WA Web v${res.version.join(".")} (isLatest: ${res.isLatest})`);
      return res.version;
    }
  } catch (e) {
    console.warn("fetchLatestWaWebVersion failed, falling back:", e?.message);
  }
  const fallback = await fetchLatestBaileysVersion();
  console.log(`Using fallback WA Web v${fallback.version.join(".")} (isLatest: ${fallback.isLatest})`);
  return fallback.version;
}

async function startBridge() {
  const { state, saveCreds } = await useMultiFileAuthState("./auth_info");
  const version = await getWaVersion();

  sock = makeWASocket({
    version,
    auth: state,
    browser: Browsers.ubuntu("Chrome"),
    syncFullHistory: false,
    connectTimeoutMs: 60_000,
    logger: pino({ level: "warn" }),
    printQRInTerminal: false,
  });

  sock.ev.on("creds.update", saveCreds);

  sock.ev.on("connection.update", (update) => {
    const { connection, lastDisconnect, qr } = update;
    if (qr) {
      latestQr = qr;
      bridgeConnected = false;
      console.log("\nScan this QR code with WhatsApp (Linked Devices):");
      qrcode.generate(qr, { small: true });
    }
    if (connection === "open") {
      bridgeConnected = true;
      latestQr = null;
      console.log("Baileys WhatsApp bridge connected!");
    } else if (connection === "close") {
      bridgeConnected = false;
      const statusCode = lastDisconnect?.error?.output?.statusCode;
      const errMsg = lastDisconnect?.error?.message || "unknown";
      if (statusCode === DisconnectReason.loggedOut) {
        console.warn("Session logged out (401). Clearing auth_info and generating fresh QR...");
        fs.rmSync("./auth_info", { recursive: true, force: true });
        setTimeout(startBridge, 1500);
        return;
      }
      console.warn(
        `WhatsApp connection closed (code=${statusCode}, err=${errMsg}). Reconnecting...`
      );
      setTimeout(startBridge, 3000);
    }
  });

  sock.ev.on("messages.upsert", async ({ messages, type }) => {
    if (type !== "notify") return;

    for (const msg of messages) {
      try {
        if (!msg.message || msg.key.fromMe) continue;
        const jid = msg.key.remoteJid || "";
        if (!jid || jid.endsWith("@g.us") || jid === "status@broadcast") continue;

        const resolvedJid = msg.key.remoteJidAlt || jid;
        const senderPhone = `+${resolvedJid.split("@")[0].replace(/\D/g, "")}`;
        phoneToJid.set(senderPhone, jid);
        const wamid = msg.key.id || `baileys-${Date.now()}`;
        const content = msg.message;

        const text =
          content.conversation ||
          content.extendedTextMessage?.text ||
          content.imageMessage?.caption ||
          content.documentMessage?.caption ||
          "";

        let mediaType = "text";
        let fileBuffer = null;
        let fileName = "media.bin";
        let mimeType = "application/octet-stream";

        if (content.audioMessage) {
          mediaType = "audio";
          fileName = "voice.ogg";
          mimeType = content.audioMessage.mimetype || "audio/ogg";
          fileBuffer = await downloadMediaMessage(msg, "buffer", {});
        } else if (content.imageMessage) {
          mediaType = "image";
          fileName = "photo.jpg";
          mimeType = content.imageMessage.mimetype || "image/jpeg";
          fileBuffer = await downloadMediaMessage(msg, "buffer", {});
        } else if (content.documentMessage) {
          mediaType = "document";
          fileName = content.documentMessage.fileName || "document.pdf";
          mimeType = content.documentMessage.mimetype || "application/pdf";
          fileBuffer = await downloadMediaMessage(msg, "buffer", {});
        }

        const form = new FormData();
        form.append("sender_phone", senderPhone);
        form.append("wamid", wamid);
        form.append("media_type", mediaType);
        if (text) form.append("text", text);
        if (fileBuffer) {
          const blob = new Blob([fileBuffer], { type: mimeType });
          form.append("file", blob, fileName);
        }

        const resp = await fetch(RUST_INBOUND_URL, {
          method: "POST",
          body: form,
        });
        console.log(
          `Forwarded ${mediaType} from ${senderPhone} (${wamid}) -> Rust HTTP ${resp.status}`
        );
      } catch (err) {
        console.error("Failed to process inbound Baileys message:", err);
      }
    }
  });
}

function startSendServer() {
  const server = http.createServer(async (req, res) => {
    if (req.method === "GET" && req.url === "/status") {
      if (BRIDGE_SECRET && req.headers["x-bridge-secret"] !== BRIDGE_SECRET) {
        res.writeHead(401);
        res.end("Unauthorized");
        return;
      }
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(
        JSON.stringify({
          connected: bridgeConnected,
          has_qr: Boolean(latestQr),
          user_id: sock?.user?.id || null,
          user_name: sock?.user?.name || null,
        })
      );
      return;
    }

    if (req.method !== "POST" || req.url !== "/send") {
      res.writeHead(404);
      res.end("Not found");
      return;
    }

    if (BRIDGE_SECRET && req.headers["x-bridge-secret"] !== BRIDGE_SECRET) {
      res.writeHead(401);
      res.end("Unauthorized");
      return;
    }

    let raw = "";
    for await (const chunk of req) raw += chunk;

    try {
      const { to, text } = JSON.parse(raw);
      if (!sock) {
        res.writeHead(503);
        res.end("WhatsApp socket not ready");
        return;
      }
      const digits = String(to).replace(/\D/g, "");
      const normalized = `+${digits}`;
      const jid = phoneToJid.get(normalized) || `${digits}@s.whatsapp.net`;
      await sock.sendMessage(jid, { text: String(text) });
      console.log(`Sent WhatsApp reply to ${jid}`);
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify({ ok: true, jid }));
    } catch (err) {
      console.error("Failed to send WhatsApp message:", err);
      res.writeHead(500);
      res.end(String(err));
    }
  });

  server.listen(BRIDGE_PORT, "127.0.0.1", () => {
    console.log(`Baileys outbound listener on http://127.0.0.1:${BRIDGE_PORT}/send`);
  });
}

startSendServer();
startBridge();
