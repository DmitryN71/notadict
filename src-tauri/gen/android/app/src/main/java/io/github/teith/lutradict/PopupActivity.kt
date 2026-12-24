package io.github.teith.lutradict

import android.content.res.Configuration
import android.os.Bundle
import android.view.KeyEvent
import android.webkit.WebView
import dict.host.Popup
import dict.host.prepare
import dict.host.release
import dict.host.shape
import dict.host.takeBack
import dict.host.turnPage

/** Words from other apps, in a window over them. */
class PopupActivity : TauriActivity(), Popup {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    shape(this)
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    shape(this)
  }

  override fun onDestroy() {
    super.onDestroy()
    release(this)
  }

  override fun onWebViewCreate(webView: WebView) = prepare(this, webView)

  override fun dispatchKeyEvent(event: KeyEvent) = turnPage(this, event) || super.dispatchKeyEvent(event)

  override fun onWebViewHistoryChanged(webView: WebView) {
    super.onWebViewHistoryChanged(webView)
    takeBack(this, webView)
  }
}
