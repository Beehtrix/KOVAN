"""Optional one-window GTK browser. Embedded in Kovan and launched on request."""

import ipaddress
import sys
from urllib.parse import urlsplit


def allowed_url(uri):
    """Accept HTTPS or explicit loopback HTTP, without inline credentials."""
    if not uri or "\\" in uri or any(c.isspace() or ord(c) < 32 or ord(c) == 127 for c in uri):
        return False
    try:
        parsed = urlsplit(uri)
        host = parsed.hostname
        if not host or parsed.username is not None or parsed.port == 0:
            return False
        if parsed.scheme == "https":
            return True
        return parsed.scheme == "http" and (
            host == "localhost" or ("%" not in host and ipaddress.ip_address(host).is_loopback)
        )
    except ValueError:
        return False


WELCOME = """<!doctype html>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Kovan</title>
<style>
*{box-sizing:border-box}
body{margin:0;background:#14171b;color:#f5f1e9;font:16px system-ui,sans-serif;
     min-height:100vh;display:grid;place-items:center}
main{width:min(86vw,920px);padding:48px 0}
section{display:flex;align-items:center;justify-content:space-between;gap:24px}
small{color:#ffbf47;letter-spacing:3px;font:bold 12px monospace}
h1{font-size:clamp(36px,5vw,62px);line-height:1.08;letter-spacing:-.05em;margin:.42em 0}
p{color:#adb4bd;line-height:1.6;max-width:420px}
svg{width:34%;flex-shrink:0}
footer{display:flex;gap:20px 36px;flex-wrap:wrap;margin-top:54px;padding-top:28px;
       border-top:1px solid #35393f;color:#bdc4cb;font-size:14px}
kbd{background:#22262c;border:1px solid #41464f;border-radius:6px;
    padding:5px 8px;color:#f3f1ed;margin-right:6px}
@media(max-width:650px){svg{display:none}}
</style>
<main><section><div>
<small>KOVAN &nbsp; / &nbsp; BROWSER</small>
<h1>Preview your work.</h1>
<p>Enter an HTTPS address or a local server such as
<strong>http://localhost:3000</strong> in the bar above.</p>
<p>This window keeps its own temporary session.</p>
</div>
<svg viewBox="0 0 300 320" fill="none" aria-hidden="true">
<defs><path id="cell" d="M0 -48L42 -24V24L0 48L-42 24V-24Z"/></defs>
<g transform="translate(150 160)" stroke="#66512f" stroke-width="2">
<use href="#cell" x="-92"/><use href="#cell" x="92"/>
<use href="#cell" x="-46" y="-80"/><use href="#cell" x="46" y="80"/>
<use href="#cell" x="-46" y="80" fill="#30291f" stroke="#aa8037"/>
<use href="#cell" x="46" y="-80" fill="#30291f" stroke="#aa8037"/>
<use href="#cell" fill="#ffbf47" stroke="#ffbf47"/>
<path d="M-19 -11L-6 1L-19 13M2 13H19" stroke="#201a12" stroke-width="5"/>
</g></svg></section>
<footer><span><kbd>Ctrl L</kbd> Address</span><span><kbd>Ctrl R</kbd> Reload</span>
<span><kbd>Ctrl Q</kbd> Close window</span></footer></main>"""

STYLE = b"""
#kovan { background: #14171b; }
#bar { background: #20242a; padding: 10px 14px; }
#bar label { color: #ffc350; font-weight: bold; letter-spacing: 2px; }
#bar button { background: transparent; color: #e3e5e8; box-shadow: none;
              border: none; border-radius: 7px; padding: 5px; }
#bar button:hover { background: #373d45; }
#bar button:disabled { color: #656d77; }
#bar entry { color: #f3f4f6; background: #121519; border: 1px solid #40454d;
             border-radius: 8px; padding: 4px 10px; box-shadow: none; }
#bar entry:focus { border-color: #ffbf47; }
#alert { background: #403120; color: #ffdc99; padding: 9px 14px; }
#kovan progressbar trough, #kovan progressbar progress {
  min-height: 3px; border: none; border-radius: 0; background: #20242a;
}
#kovan progressbar progress { background: #ffbf47; }
"""


class Browser:
    def __init__(self):
        self.window = Gtk.Window(title="Kovan Browser")
        self.window.set_name("kovan")
        self.window.set_default_size(1100, 720)
        self.window.connect("destroy", Gtk.main_quit)
        self.window.connect("key-press-event", self.shortcut)
        css = Gtk.CssProvider()
        css.load_from_data(STYLE)
        Gtk.StyleContext.add_provider_for_screen(
            self.window.get_screen(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        self.window.add(box)
        bar = Gtk.Box(spacing=7)
        bar.set_name("bar")
        box.pack_start(bar, False, False, 0)
        bar.pack_start(Gtk.Label(label="KOVAN"), False, False, 7)

        context = WebKit.WebContext.new_ephemeral()
        context.connect("download-started", lambda _, download: download.cancel())
        self.view = WebKit.WebView.new_with_context(context)
        settings = self.view.get_settings()
        settings.set_allow_file_access_from_file_urls(False)
        settings.set_allow_universal_access_from_file_urls(False)
        settings.set_javascript_can_open_windows_automatically(False)
        settings.set_media_playback_requires_user_gesture(True)
        self.view.connect("decide-policy", self.policy)
        self.view.connect("permission-request", lambda _, req: req.deny() or True)
        self.view.connect("run-file-chooser", lambda _, req: req.cancel() or True)
        self.view.connect("authenticate", lambda _, req: req.cancel() or True)
        self.view.connect("context-menu", lambda *_: True)
        self.view.connect("load-failed", self.failed)
        self.view.connect("load-changed", self.changed)
        self.view.connect("notify::estimated-load-progress", self.progress)
        self.view.connect("notify::uri", self.sync_address)
        self.view.connect("web-process-terminated", lambda *_: self.warn("Page stopped. Press Ctrl R to retry."))

        def button(icon, tooltip, action):
            item = Gtk.Button.new_from_icon_name(icon + "-symbolic", Gtk.IconSize.BUTTON)
            item.set_tooltip_text(tooltip)
            item.connect("clicked", lambda _: action())
            bar.pack_start(item, False, False, 0)
            return item

        self.back = button("go-previous", "Back", self.view.go_back)
        self.forward = button("go-next", "Forward", self.view.go_forward)
        button("view-refresh", "Reload (Ctrl R)", self.reload)
        button("go-home", "Welcome", self.home)
        self.address = Gtk.Entry()
        self.address.set_placeholder_text("HTTPS or local address    ·    Ctrl L")
        self.address.connect("activate", lambda entry: self.navigate(entry.get_text().strip()))
        bar.pack_start(self.address, True, True, 0)
        button("go-jump", "Open address", self.address.activate)
        self.meter = Gtk.ProgressBar()
        box.pack_start(self.meter, False, False, 0)
        self.alert = Gtk.Label(xalign=0)
        self.alert.set_name("alert")
        self.alert.set_line_wrap(True)
        self.alert.set_no_show_all(True)
        box.pack_start(self.alert, False, False, 0)
        box.pack_start(self.view, True, True, 0)
        self.window.show_all()

    def warn(self, message):
        self.alert.set_text(message)
        self.alert.show()
        self.meter.set_fraction(0)

    def home(self):
        self.address.set_text("")
        self.view.load_html(WELCOME, None)
        self.address.grab_focus()

    def navigate(self, uri):
        if not uri:
            self.home()
        elif allowed_url(uri):
            self.view.grab_focus()
            self.view.load_uri(uri)
        else:
            self.warn("Enter an HTTPS URL or a loopback HTTP address without credentials.")

    def reload(self):
        if self.view.get_uri() in (None, "about:blank"):
            self.home()
        else:
            self.view.reload()

    def policy(self, _, decision, kind):
        if kind == WebKit.PolicyDecisionType.NAVIGATION_ACTION:
            uri = decision.get_navigation_action().get_request().get_uri()
            if uri == "about:blank" or allowed_url(uri):
                decision.use()
                return True
        elif kind == WebKit.PolicyDecisionType.RESPONSE:
            uri = decision.get_response().get_uri()
            if (uri == "about:blank" or allowed_url(uri)) and decision.is_mime_type_supported():
                decision.use()
                return True
        decision.ignore()
        self.warn("This window only opens supported web pages. Pop-ups and downloads are disabled.")
        return True

    def failed(self, _, event, uri, error):
        if error.matches(WebKit.NetworkError.quark(), WebKit.NetworkError.CANCELLED):
            return True
        if error.matches(WebKit.PolicyError.quark(), WebKit.PolicyError.FRAME_LOAD_INTERRUPTED_BY_POLICY_CHANGE):
            return True
        self.warn("Could not open the page. Check the address and server, then press Ctrl R.")
        return True

    def changed(self, view, event):
        if event == WebKit.LoadEvent.STARTED:
            self.alert.hide()
        self.back.set_sensitive(view.can_go_back())
        self.forward.set_sensitive(view.can_go_forward())
        self.progress(view, None)

    def progress(self, view, _):
        self.meter.set_fraction(view.get_estimated_load_progress() if view.is_loading() else 0)

    def sync_address(self, view, _):
        uri = view.get_uri()
        self.address.set_text("" if uri in (None, "about:blank") else uri)

    def shortcut(self, _, event):
        if not event.state & Gdk.ModifierType.CONTROL_MASK:
            return False
        key = Gdk.keyval_to_lower(event.keyval)
        if key == Gdk.KEY_l:
            self.address.grab_focus()
            self.address.select_region(0, -1)
        elif key == Gdk.KEY_r:
            self.reload()
        elif key == Gdk.KEY_q:
            self.window.destroy()
        else:
            return False
        return True


if __name__ == "__main__":
    if len(sys.argv) > 2 or (len(sys.argv) == 2 and not allowed_url(sys.argv[1])):
        sys.exit("Usage: kovan browse [HTTPS URL or loopback HTTP URL]")
    try:
        import gi

        gi.require_version("Gtk", "3.0")
        gi.require_version("Gdk", "3.0")
        gi.require_version("WebKit2", "4.1")
        from gi.repository import Gdk, Gtk, WebKit2 as WebKit
    except (ImportError, ValueError):
        sys.exit("Kovan Browser requires PyGObject, GTK 3 and WebKitGTK 4.1.")
    if not Gdk.Display.get_default():
        sys.exit("Kovan Browser needs a graphical desktop.")
    browser = Browser()
    browser.navigate(sys.argv[1] if len(sys.argv) == 2 else "")
    Gtk.main()
