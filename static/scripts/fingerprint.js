/* ethang.dev fingerprint probe.
 *
 * Reads what a browser will hand to any page that asks, and writes each
 * answer into the table cell that names it. It sends nothing anywhere: there
 * is no request, no beacon, no socket, and no image. The only place a value
 * goes is the cell you are looking at.
 *
 * The build inlines this file into one page and publishes nothing. See
 * src/probe.rs and tests/inline_script.rs.
 */
(function () {
  "use strict";

  var cells = {};
  var found = document.querySelectorAll("[data-k]");
  for (var i = 0; i < found.length; i += 1) {
    cells[found[i].getAttribute("data-k")] = found[i];
  }

  function put(key, value) {
    var cell = cells[key];
    if (cell) cell.textContent = value;
  }

  function attempt(fn, fallback) {
    try {
      var value = fn();
      return value === undefined || value === null || value === "" ? fallback : value;
    } catch (error) {
      return fallback;
    }
  }

  function media(query) {
    return !!(window.matchMedia && window.matchMedia(query).matches);
  }

  function yes(flag) {
    return flag ? "yes" : "no";
  }

  function hash(text) {
    var h = 2166136261;
    for (var i = 0; i < text.length; i += 1) {
      h ^= text.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return (h >>> 0).toString(16).padStart(8, "0");
  }

  /* ── What CSS answers on its own ─────────────────────────────────── */

  put("scheme", media("(prefers-color-scheme: dark)") ? "dark" :
    media("(prefers-color-scheme: light)") ? "light" : "no preference");
  put("motion", media("(prefers-reduced-motion: reduce)") ? "reduce" : "no-preference");
  put("contrast", media("(prefers-contrast: more)") ? "more" :
    media("(prefers-contrast: less)") ? "less" :
    media("(prefers-contrast: custom)") ? "custom" : "no-preference");
  put("forced", media("(forced-colors: active)") ? "active" : "none");
  put("pointer", (media("(pointer: fine)") ? "fine" : media("(pointer: coarse)") ? "coarse" : "none") +
    ", " + (media("(hover: hover)") ? "hover" : "no hover"));
  put("gamut", media("(color-gamut: rec2020)") ? "rec2020" : media("(color-gamut: p3)") ? "p3" : "sRGB");
  put("display", media("(display-mode: standalone)") ? "standalone" :
    media("(display-mode: minimal-ui)") ? "minimal-ui" :
    media("(display-mode: fullscreen)") ? "fullscreen" : "browser tab");
  put("dpr", String(window.devicePixelRatio || 1) + "x");
  put("viewport", window.innerWidth + " x " + window.innerHeight);
  put("depth", screen.colorDepth + "-bit");

  /* ── What the browser says about itself ──────────────────────────── */

  put("ua", navigator.userAgent);
  put("platform", attempt(function () {
    return navigator.userAgentData && navigator.userAgentData.platform;
  }, navigator.platform || "unknown"));
  put("lang", (navigator.languages || [navigator.language]).join(", "));
  put("tz", attempt(function () {
    var offset = -new Date().getTimezoneOffset() / 60;
    var sign = offset >= 0 ? "+" : "-";
    return Intl.DateTimeFormat().resolvedOptions().timeZone + ", UTC" + sign + Math.abs(offset);
  }, "unknown"));
  put("screen", screen.width + " x " + screen.height + " (" + screen.availWidth + " x " + screen.availHeight + " usable)");
  put("cores", navigator.hardwareConcurrency ? navigator.hardwareConcurrency + " logical cores" : "not exposed");
  put("memory", navigator.deviceMemory ? "about " + navigator.deviceMemory + " GB" : "not exposed");
  put("touch", navigator.maxTouchPoints ? navigator.maxTouchPoints + " touch points" : "none");
  put("cookies", yes(navigator.cookieEnabled));
  put("dnt", navigator.doNotTrack === "1" || navigator.globalPrivacyControl ? "set" : "not set");
  put("plugins", navigator.plugins ? navigator.plugins.length + " entries" : "not exposed");
  put("pdf", yes(navigator.pdfViewerEnabled));
  put("net", attempt(function () {
    var c = navigator.connection || navigator.mozConnection || navigator.webkitConnection;
    if (!c) return "not exposed";
    return (c.effectiveType || "unknown") + ", " + (c.downlink || "?") + " Mb/s, " + (c.rtt || "?") + " ms";
  }, "not exposed"));

  /* ── Rendered output: canvas and WebGL ───────────────────────────── */

  put("canvas", attempt(function () {
    var canvas = document.createElement("canvas");
    canvas.width = 240;
    canvas.height = 60;
    var ctx = canvas.getContext("2d");
    ctx.textBaseline = "top";
    ctx.font = "16px Arial";
    ctx.fillStyle = "#f60";
    ctx.fillRect(125, 1, 62, 20);
    ctx.fillStyle = "#069";
    ctx.fillText("ethang.dev fingerprint 123", 2, 15);
    ctx.fillStyle = "rgba(102, 204, 0, 0.7)";
    ctx.fillText("ethang.dev fingerprint 123", 4, 17);
    return hash(canvas.toDataURL());
  }, "blocked"));

  put("gpu", attempt(function () {
    var canvas = document.createElement("canvas");
    var gl = canvas.getContext("webgl") || canvas.getContext("experimental-webgl");
    if (!gl) return "no WebGL";
    var info = gl.getExtension("WEBGL_debug_renderer_info");
    if (!info) return "renderer hidden";
    return gl.getParameter(info.UNMASKED_VENDOR_WEBGL) + " / " + gl.getParameter(info.UNMASKED_RENDERER_WEBGL);
  }, "blocked"));

  /* ── Installed fonts, measured against three generic families ────── */

  put("fonts", attempt(function () {
    var probe = "mmmmmmmmmmlliWWWWWWWWWW";
    var base = ["monospace", "sans-serif", "serif"];
    var canvas = document.createElement("canvas");
    var ctx = canvas.getContext("2d");
    var widths = {};
    var b, j;
    for (b = 0; b < base.length; b += 1) {
      ctx.font = "72px " + base[b];
      widths[base[b]] = ctx.measureText(probe).width;
    }
    var names = [
      "Arial", "Avenir", "Baskerville", "Book Antiqua", "Calibri", "Cambria", "Candara",
      "Cantarell", "Century Gothic", "Comic Sans MS", "Consolas", "Constantia", "Corbel",
      "Courier New", "DejaVu Sans", "Didot", "Droid Sans", "Fira Sans", "Franklin Gothic Medium",
      "Futura", "Gabriola", "Garamond", "Geneva", "Georgia", "Helvetica", "Helvetica Neue",
      "Hoefler Text", "Impact", "Inter", "Liberation Sans", "Lucida Console",
      "Lucida Sans Unicode", "Marker Felt", "Menlo", "Microsoft Sans Serif", "Monaco",
      "Noto Sans", "Optima", "Palatino Linotype", "Papyrus", "Roboto", "Rockwell",
      "San Francisco", "Segoe UI", "Tahoma", "Times New Roman", "Trebuchet MS", "Ubuntu",
      "Verdana"
    ];
    var detected = [];
    for (var i = 0; i < names.length; i += 1) {
      for (j = 0; j < base.length; j += 1) {
        ctx.font = "72px \"" + names[i] + "\", " + base[j];
        if (ctx.measureText(probe).width !== widths[base[j]]) {
          detected.push(names[i]);
          break;
        }
      }
    }
    if (!detected.length) return "none of " + names.length + " probes matched";
    var shown = detected.slice(0, 6).join(", ");
    return detected.length + " of " + names.length + " found: " + shown +
      (detected.length > 6 ? ", and " + (detected.length - 6) + " more" : "");
  }, "blocked"));

  /* ── Audio: the shape of a rendered oscillator ───────────────────── */

  var Offline = window.OfflineAudioContext || window.webkitOfflineAudioContext;
  if (Offline) {
    try {
      var audio = new Offline(1, 5000, 44100);
      var osc = audio.createOscillator();
      osc.type = "triangle";
      osc.frequency.value = 10000;
      var comp = audio.createDynamicsCompressor();
      osc.connect(comp);
      comp.connect(audio.destination);
      osc.start(0);
      audio.oncomplete = function (event) {
        var data = event.renderedBuffer.getChannelData(0);
        var sum = 0;
        for (var n = 4500; n < 5000; n += 1) sum += Math.abs(data[n]);
        put("audio", hash(String(sum)));
      };
      audio.startRendering();
    } catch (error) {
      put("audio", "blocked");
    }
  } else {
    put("audio", "not exposed");
  }

  /* ── Ad blocker: a bait element the filter lists hide ────────────── */

  put("adblock", attempt(function () {
    var bait = document.createElement("div");
    bait.setAttribute("class", "adsbox ad-banner pub_300x250");
    bait.setAttribute("aria-hidden", "true");
    bait.style.cssText = "position:absolute;left:-9999px;height:10px;width:10px;";
    document.body.appendChild(bait);
    var hidden = bait.offsetHeight === 0 || bait.offsetParent === null;
    document.body.removeChild(bait);
    return hidden ? "likely present" : "not detected";
  }, "blocked"));

  /* ── Voice list: a per-machine list of installed engines ─────────── */

  function voices() {
    var list = window.speechSynthesis && window.speechSynthesis.getVoices();
    if (!list) return "not exposed";
    return list.length + " voices" + (list.length ? ", e.g. " + list[0].name.slice(0, 32) : "");
  }
  put("voices", attempt(voices, "not exposed"));
  if (window.speechSynthesis) {
    window.speechSynthesis.onvoiceschanged = function () {
      put("voices", attempt(voices, "not exposed"));
    };
  }

  /* ── Async reads: storage, battery, devices, permissions, WebRTC ─── */

  if (navigator.userAgentData && navigator.userAgentData.getHighEntropyValues) {
    navigator.userAgentData.getHighEntropyValues(["architecture", "bitness", "platformVersion", "uaFullVersion"])
      .then(function (v) {
        var bits = [];
        if (v.architecture) bits.push(v.architecture + (v.bitness ? " " + v.bitness + "-bit" : ""));
        if (v.platformVersion) bits.push("platform " + v.platformVersion);
        if (v.uaFullVersion) bits.push("build " + v.uaFullVersion);
        put("arch", bits.join(", ") || "reported nothing");
      }, function () {
        put("arch", "refused");
      });
  } else {
    put("arch", "not exposed");
  }

  if (navigator.storage && navigator.storage.estimate) {
    navigator.storage.estimate().then(function (e) {
      put("storage", (e.quota / 1073741824).toFixed(1) + " GB quota");
    }, function () {
      put("storage", "refused");
    });
  } else {
    put("storage", "not exposed");
  }

  if (navigator.getBattery) {
    navigator.getBattery().then(function (b) {
      put("battery", Math.round(b.level * 100) + "%" + (b.charging ? ", charging" : ", on battery"));
    }, function () {
      put("battery", "refused");
    });
  } else {
    put("battery", "not exposed");
  }

  if (navigator.mediaDevices && navigator.mediaDevices.enumerateDevices) {
    navigator.mediaDevices.enumerateDevices().then(function (list) {
      var counts = { audioinput: 0, audiooutput: 0, videoinput: 0 };
      for (var n = 0; n < list.length; n += 1) {
        if (counts[list[n].kind] !== undefined) counts[list[n].kind] += 1;
      }
      put("devices", counts.videoinput + " cameras, " + counts.audioinput + " microphones, " + counts.audiooutput + " speakers");
    }, function () {
      put("devices", "refused");
    });
  } else {
    put("devices", "not exposed");
  }

  if (navigator.permissions && navigator.permissions.query) {
    var names = ["geolocation", "camera", "microphone", "notifications"];
    Promise.all(names.map(function (name) {
      return navigator.permissions.query({ name: name }).then(function (status) {
        return name + ": " + status.state;
      }, function () {
        return name + ": n/a";
      });
    })).then(function (rows) {
      put("permissions", rows.join(", "));
    }, function () {
      put("permissions", "refused");
    });
  } else {
    put("permissions", "not exposed");
  }

  if (window.RTCPeerConnection) {
    try {
      var pc = new RTCPeerConnection({ iceServers: [] });
      var settled = false;
      var finish = function (value) {
        if (settled) return;
        settled = true;
        put("rtc", value);
        try { pc.close(); } catch (error) { /* already closed */ }
      };
      pc.createDataChannel("probe");
      pc.onicecandidate = function (event) {
        if (!event.candidate) return;
        var parts = event.candidate.candidate.split(" ");
        finish(parts[4] || "candidate");
      };
      pc.createOffer().then(function (offer) {
        return pc.setLocalDescription(offer);
      }).catch(function () {
        finish("blocked");
      });
      setTimeout(function () { finish("no candidate in 1s"); }, 1000);
    } catch (error) {
      put("rtc", "blocked");
    }
  } else {
    put("rtc", "not exposed");
  }
})();
