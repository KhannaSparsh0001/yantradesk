import fs from "node:fs";
import http from "node:http";
import { randomBytes } from "node:crypto";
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
const SELF_CHAT_TEST_ENABLED = process.env.SELF_CHAT_TEST_ENABLED === "true";
const BRIDGE_MESSAGE_PREFIX = "594454";

let sock = null;
let bridgeConnected = false;
let latestQr = null;
const phoneToJid = new Map();
const lidToPhone = new Map();

function syncContacts(contacts) {
  for (const c of contacts || []) {
    const id = c?.id || "";
    const lid = c?.lid || "";
    if (id.endsWith("@s.whatsapp.net") && lid.endsWith("@lid")) {
      const phone = `+${id.split("@")[0].replace(/\D/g, "")}`;
      if (phone.length > 5) {
        lidToPhone.set(lid, phone);
        phoneToJid.set(phone, lid);
      }
    }
  }
}

async function resolvePhoneToLidAndJid(digits) {
  const normalized = `+${digits}`;
  const candidates = [];
  const cached = phoneToJid.get(normalized);
  if (cached) candidates.push(cached);

  if (sock) {
    try {
      const results = await sock.onWhatsApp(digits);
      const wa = Array.isArray(results) ? results[0] : null;
      if (wa?.exists) {
        if (wa.lid) {
          lidToPhone.set(wa.lid, normalized);
          phoneToJid.set(normalized, wa.lid);
          if (!candidates.includes(wa.lid)) candidates.unshift(wa.lid);
        }
        if (wa.jid && !candidates.includes(wa.jid)) {
          candidates.push(wa.jid);
        }
      }
    } catch (e) {
      console.warn("onWhatsApp lookup failed:", e?.message);
    }
  }

  const fallback = `${digits}@s.whatsapp.net`;
  if (!candidates.includes(fallback)) candidates.push(fallback);
  return candidates;
}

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
    maxMsgRetryCount: 1,
    shouldIgnoreJid: (jid) =>
      typeof jid !== "string" || !jid || jid === "status@broadcast" || jid.endsWith("@g.us"),
    logger: pino({ level: "warn" }),
    printQRInTerminal: false,
  });

  sock.ev.on("creds.update", saveCreds);
  sock.ev.on("contacts.upsert", syncContacts);
  sock.ev.on("contacts.update", syncContacts);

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
        if (!msg.message) continue;
        const jid = msg.key.remoteJid || "";
        if (!jid || jid.endsWith("@g.us") || jid === "status@broadcast") continue;

        let senderPhone = "";
        if (msg.key.fromMe) {
          const ownDigits = sock.user?.id?.split(/[:@]/)[0];
          const ownLid = sock.user?.lid?.split(/[:@]/)[0];
          const selfJids = [`${ownDigits}@s.whatsapp.net`];
          if (ownLid) selfJids.push(`${ownLid}@lid`);
          const inSelfChat = selfJids.includes(jid) || selfJids.includes(msg.key.remoteJidAlt);
          if (!SELF_CHAT_TEST_ENABLED || !ownDigits || !inSelfChat ||
              msg.key.id?.startsWith(BRIDGE_MESSAGE_PREFIX)) continue;
          senderPhone = `+${ownDigits}`;
        } else {
          // Some Baileys versions expose the phone in senderPn instead of remoteJidAlt.
          const phoneMatch = [jid, msg.key.remoteJidAlt, msg.key.senderPn]
            .map((address) => address?.match(/^(\d+)(?::\d+)?@s\.whatsapp\.net$/))
            .find(Boolean);
          if (phoneMatch) {
            senderPhone = `+${phoneMatch[1]}`;
            if (jid.endsWith("@lid")) lidToPhone.set(jid, senderPhone);
          } else {
            senderPhone = lidToPhone.get(jid);
            if (!senderPhone) {
              console.warn("Skipping inbound message because WhatsApp did not provide a resolvable sender phone number.");
              continue;
            }
          }
        }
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

    if (req.method === "POST" && req.url === "/resolve") {
      if (BRIDGE_SECRET && req.headers["x-bridge-secret"] !== BRIDGE_SECRET) {
        res.writeHead(401);
        res.end("Unauthorized");
        return;
      }
      let raw = "";
      for await (const chunk of req) raw += chunk;
      try {
        const { phone } = JSON.parse(raw);
        const digits = String(phone || "").replace(/\D/g, "");
        const candidates = digits ? await resolvePhoneToLidAndJid(digits) : [];
        res.writeHead(200, { "Content-Type": "application/json" });
        res.end(JSON.stringify({ ok: true, candidates }));
      } catch (err) {
        res.writeHead(500);
        res.end(String(err));
      }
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
      const ownDigits = (sock.user?.id || "").split(":")[0].split("@")[0].replace(/\D/g, "");
      let candidates;
      if (ownDigits && ownDigits === digits) {
        const ownLid = sock.user?.lid ? `${sock.user.lid.split(":")[0]}@lid` : null;
        candidates = ownLid ? [ownLid, `${ownDigits}@s.whatsapp.net`] : [`${ownDigits}@s.whatsapp.net`];
      } else {
        candidates = await resolvePhoneToLidAndJid(digits);
      }

      let lastErr = null;
      let sentJid = null;
      for (const jid of candidates) {
        try {
          const messageId = BRIDGE_MESSAGE_PREFIX + randomBytes(9).toString("hex").toUpperCase();
          await sock.sendMessage(jid, { text: String(text) }, { messageId });
          sentJid = jid;
          phoneToJid.set(`+${digits}`, jid);
          console.log(`Sent WhatsApp reply to ${jid} (phone=+${digits})`);
          break;
        } catch (err) {
          lastErr = err;
          console.warn(`Send attempt to ${jid} failed:`, err?.message || err);
        }
      }

      if (!sentJid) {
        throw lastErr || new Error("All candidate JIDs failed");
      }

      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify({ ok: true, jid: sentJid }));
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

process.on("unhandledRejection", (reason) => {
  const msg = reason?.message || String(reason);
  console.warn("Non-fatal Baileys async error (ignored):", msg);
});

process.on("uncaughtException", (err) => {
  const msg = err?.message || String(err);
  if (
    msg.includes("bad-request") ||
    msg.includes("SessionError") ||
    msg.includes("MessageCounterError") ||
    msg.includes("Timed Out")
  ) {
    console.warn("Non-fatal Baileys socket error (ignored):", msg);
    return;
  }
  console.error("Fatal bridge error:", err);
  process.exit(1);
});

startSendServer();
startBridge();
