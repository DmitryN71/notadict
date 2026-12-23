package io.github.teith.lutradict

import android.os.Bundle
import android.webkit.WebView
import dict.host.Popup
import dict.host.prepare
import dict.host.shape
import dict.host.takeBack

/** Words from other apps, in a window over them. */
class PopupActivity : TauriActivity(), Popup {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    shape(this)
  }

  override fun onWebViewCreate(webView: WebView) = prepare(this, webView)

  override fun onWebViewHistoryChanged(webView: WebView) {
    super.onWebViewHistoryChanged(webView)
    takeBack(this, webView)
  }
}
