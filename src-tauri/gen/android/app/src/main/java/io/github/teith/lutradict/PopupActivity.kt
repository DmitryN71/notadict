package io.github.teith.lutradict

import android.os.Bundle
import android.webkit.WebView
import dict.host.Popup
import dict.host.prepare
import dict.host.shape

/** Words from other apps, in a window over them. */
class PopupActivity : TauriActivity(), Popup {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    shape(this)
  }

  override fun onWebViewCreate(webView: WebView) = prepare(this, webView)
}
