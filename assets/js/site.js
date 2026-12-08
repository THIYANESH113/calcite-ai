/* Calcite website behavior. No tracking, no cookies, no network calls. */
(function () {
  "use strict";

  function $(selector, root) {
    return (root || document).querySelector(selector);
  }

  function $$(selector, root) {
    return Array.prototype.slice.call((root || document).querySelectorAll(selector));
  }

  /* Theme toggle — in-memory only. The site stores nothing about you. */
  function initTheme() {
    var button = $("[data-theme-toggle]");
    if (!button) return;

    function label() {
      var dark = document.documentElement.getAttribute("data-theme") === "dark";
      button.setAttribute("aria-label", dark ? "Switch to light mode" : "Switch to dark mode");
      button.textContent = dark ? "☼" : "☾";
    }

    button.addEventListener("click", function () {
      var dark = document.documentElement.getAttribute("data-theme") === "dark";
      document.documentElement.setAttribute("data-theme", dark ? "light" : "dark");
      label();
    });

    label();
  }

  /* Mobile navigation sheet. */
  function initNav() {
    var open = $("[data-nav-open]");
    var close = $("[data-nav-close]");
    if (!open || !close) return;

    open.addEventListener("click", function () {
      document.body.classList.add("nav-open");
      close.focus();
    });
    close.addEventListener("click", function () {
      document.body.classList.remove("nav-open");
      open.focus();
    });
    $$(".mobile-sheet a").forEach(function (link) {
      link.addEventListener("click", function () {
        document.body.classList.remove("nav-open");
      });
    });
  }

  /* Copy feedback: Copy -> Copied ✓ for 1.6s. No toast. */
  function initCopy() {
    $$("[data-copy]").forEach(function (button) {
      button.addEventListener("click", function () {
        var value = button.getAttribute("data-copy");
        if (!value) return;
        var original = button.textContent;

        function done() {
          button.textContent = "Copied ✓";
          button.setAttribute("data-copied", "true");
          window.setTimeout(function () {
            button.textContent = original;
            button.removeAttribute("data-copied");
          }, 1600);
        }

        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(value).then(done, function () {
            button.textContent = "Copy failed";
            window.setTimeout(function () { button.textContent = original; }, 1600);
          });
        } else {
          var area = document.createElement("textarea");
          area.value = value;
          area.setAttribute("readonly", "");
          area.style.position = "fixed";
          area.style.opacity = "0";
          document.body.appendChild(area);
          area.select();
          try {
            document.execCommand("copy");
            done();
          } catch (err) {
            button.textContent = "Copy failed";
            window.setTimeout(function () { button.textContent = original; }, 1600);
          }
          document.body.removeChild(area);
        }
      });
    });
  }

  /* OS-aware primary CTA and tab default. */
  function detectOS() {
    var ua = navigator.userAgent || "";
    if (/Windows/i.test(ua)) return "Windows";
    if (/Mac|iPhone|iPad/i.test(ua)) return "macOS";
    if (/Linux|X11/i.test(ua)) return "Linux";
    return "macOS";
  }

  function initOS() {
    var os = detectOS();
    $$("[data-os-label]").forEach(function (node) {
      node.textContent = "Download for " + os;
    });
    $$("[data-os-tab]").forEach(function (tab) {
      var active = tab.getAttribute("data-os-tab") === os;
      tab.setAttribute("aria-selected", active ? "true" : "false");
      var panelId = tab.getAttribute("aria-controls");
      var panel = document.getElementById(panelId);
      if (panel) panel.hidden = !active;

      tab.addEventListener("click", function () {
        $$("[data-os-tab]").forEach(function (other) {
          other.setAttribute("aria-selected", "false");
          var otherPanel = document.getElementById(other.getAttribute("aria-controls"));
          if (otherPanel) otherPanel.hidden = true;
        });
        tab.setAttribute("aria-selected", "true");
        if (panel) panel.hidden = false;
      });
    });
  }

  /* Quant spectrum slider. */
  function initQuantSlider() {
    var slider = $("[data-quant-slider]");
    if (!slider) return;
    var cards = $$("[data-quant-card]");
    var ids = cards.map(function (card) { return card.getAttribute("data-quant-card"); });
    var fields = {
      size: $("[data-spec-size]"),
      ram: $("[data-spec-ram]"),
      speed: $("[data-spec-speed]"),
      use: $("[data-spec-use]"),
      download: $("[data-spec-download]")
    };

    function render() {
      var id = ids[Number(slider.value)] || ids[0];
      var card = cards[Number(slider.value)] || cards[0];
      if (!card) return;

      var size = card.getAttribute("data-size") || "—";
      var ram = card.getAttribute("data-ram") || "—";
      var speed = card.getAttribute("data-speed") || "—";
      var use = card.getAttribute("data-use") || "—";

      if (fields.size) fields.size.textContent = size + " GB";
      if (fields.ram) fields.ram.textContent = ram;
      if (fields.speed) fields.speed.textContent = speed;
      if (fields.use) fields.use.textContent = use;
      if (fields.download) {
        fields.download.setAttribute("data-quant", id);
        fields.download.textContent = "Copy " + id.toUpperCase() + " line";
      }
      cards.forEach(function (item) {
        item.classList.toggle("selected", item === card);
      });
    }

    slider.addEventListener("input", render);
    render();
  }

  /* Ollama install lines. Every quant has its own static terminal command in
     data-download-data; copy buttons never make a network call. */
  function initOllama() {
    var dataNode = $("[data-download-data]");
    if (!dataNode) return;
    var data;
    try {
      data = JSON.parse(dataNode.getAttribute("data-download-data") || "{}");
    } catch (err) {
      return;
    }
    var quants = data.quants || {};

    function shellFor(os) {
      var detected = detectOS();
      if (os) return os === "macos" || os === "linux" ? "posix" : os;
      return detected === "Windows" ? "windows" : "posix";
    }

    var builder = $(".ollama-builder");
    var state = {
      qid: (builder && builder.getAttribute("data-quant")) || "q3",
      os: shellFor()
    };
    if (!quants[state.qid]) state.qid = "q3";

    function command(qid, os) {
      var q = quants[qid] || quants.q3;
      if (!q) return "";
      return q[shellFor(os)] || q.windows || "";
    }

    function meta(qid) {
      var q = quants[qid] || quants.q3;
      if (!q) return "";
      return "Checks Ollama, then fetches " +
        Number(q.bytes).toLocaleString("en-US") + " bytes, registers " +
        (q.tag || "calcite:" + qid) + ", removes the downloaded GGUF after Ollama copies it, and runs it.";
    }

    var toastTimer = 0;
    function toast(message) {
      var node = $("[data-toast]");
      if (!node) return;
      node.textContent = message;
      node.classList.add("show");
      window.clearTimeout(toastTimer);
      toastTimer = window.setTimeout(function () {
        node.classList.remove("show");
      }, 2600);
    }

    function copyText(value, button, message) {
      if (!value) return;
      var original = button ? button.textContent : "";

      function done() {
        if (button) {
          button.textContent = "Copied ✓";
          button.setAttribute("data-copied", "true");
          window.setTimeout(function () {
            button.textContent = original;
            button.removeAttribute("data-copied");
          }, 1600);
        }
        toast(message || "install line copied · paste it in Terminal");
      }

      function fallback() {
        var area = document.createElement("textarea");
        area.value = value;
        area.setAttribute("readonly", "");
        area.style.position = "fixed";
        area.style.opacity = "0";
        document.body.appendChild(area);
        area.select();
        try {
          document.execCommand("copy");
          done();
        } catch (err) {
          if (button) button.textContent = "Copy failed";
          window.setTimeout(function () {
            if (button) button.textContent = original;
          }, 1600);
        }
        document.body.removeChild(area);
      }

      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(value).then(done, fallback);
      } else {
        fallback();
      }
    }

    function render() {
      if (!builder) return;
      var q = quants[state.qid] || quants.q3;
      if (!q) return;
      var code = $("[data-ollama-code]", builder);
      if (code) {
        var inner = code.querySelector("code") || code;
        inner.textContent = command(state.qid, state.os);
      }
      var tag = $("[data-ollama-tag]", builder);
      if (tag) tag.textContent = q.tag || "calcite:" + state.qid;
      var message = $("[data-ollama-meta]", builder);
      if (message) message.textContent = meta(state.qid);
      var badgeNode = $("[data-ollama-state]", builder);
      if (badgeNode) {
        badgeNode.textContent = q.ident + " · " + q.gb + " GB";
      }
      $$("[data-ollama-os]", builder).forEach(function (tab) {
        tab.setAttribute(
          "aria-pressed",
          shellFor(tab.getAttribute("data-ollama-os")) === state.os ? "true" : "false"
        );
      });
      $$("[data-ollama-quant]", builder).forEach(function (chip) {
        chip.setAttribute(
          "aria-pressed",
          chip.getAttribute("data-ollama-quant") === state.qid ? "true" : "false"
        );
      });
    }

    $$("[data-ollama-os]").forEach(function (tab) {
      tab.addEventListener("click", function () {
        state.os = shellFor(tab.getAttribute("data-ollama-os"));
        render();
      });
    });

    $$("[data-ollama-quant]").forEach(function (chip) {
      chip.addEventListener("click", function () {
        state.qid = chip.getAttribute("data-ollama-quant") || "q3";
        render();
      });
    });

    $$("[data-ollama-copy]").forEach(function (button) {
      button.addEventListener("click", function (event) {
        event.preventDefault();
        var qid = button.getAttribute("data-quant") || state.qid;
        var os = button.getAttribute("data-platform") || state.os;
        copyText(command(qid, os), button);
      });
    });

    var activeCopy = $("[data-ollama-copy-active]", builder || document);
    if (activeCopy) {
      activeCopy.addEventListener("click", function (event) {
        event.preventDefault();
        copyText(command(state.qid, state.os), activeCopy);
      });
    }

    render();
  }

  /* Command palette (⌘K / Ctrl+K). */
  function initPalette() {
    var overlay = $(".palette-overlay");
    var input = $("[data-palette-input]");
    if (!overlay || !input) return;

    function open() {
      document.body.classList.add("palette-open");
      input.value = "";
      filter("");
      input.focus();
    }

    function close() {
      document.body.classList.remove("palette-open");
    }

    function filter(query) {
      var needle = query.trim().toLowerCase();
      $$("[data-palette-row]").forEach(function (row) {
        var text = row.textContent.toLowerCase();
        row.hidden = needle.length > 0 && text.indexOf(needle) === -1;
      });
    }

    input.addEventListener("input", function () { filter(input.value); });

    var opener = $("[data-palette-open]");
    if (opener) opener.addEventListener("click", open);
    $$("[data-palette-row]").forEach(function (row) {
      row.addEventListener("click", close);
    });

    document.addEventListener("keydown", function (event) {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        open();
      }
      if (event.key === "Escape") {
        close();
        document.body.classList.remove("nav-open");
      }
    });

    overlay.addEventListener("click", function (event) {
      if (event.target === overlay) close();
    });
  }

  /* Prototype toast used by F1 first-install flow. */
  function initLaunchDemo() {
    var button = $("[data-launch-demo]");
    var toast = $("[data-toast]");
    if (!button || !toast) return;
    button.addEventListener("click", function () {
      toast.classList.add("show");
      window.setTimeout(function () { toast.classList.remove("show"); }, 5000);
    });
  }

  function init() {
    initTheme();
    initNav();
    initCopy();
    initOS();
    initQuantSlider();
    initOllama();
    initPalette();
    initLaunchDemo();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
