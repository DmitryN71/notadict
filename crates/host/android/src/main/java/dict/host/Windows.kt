package dict.host

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.graphics.Outline
import android.graphics.drawable.ColorDrawable
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewOutlineProvider
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/** Marks the activity that shows words over other apps. */
interface Popup

internal fun settings(context: Context) = context.getSharedPreferences("host", Context.MODE_PRIVATE)

/** What every window with the interface needs. */
fun prepare(activity: Activity, webView: WebView) {
    // Sounds start after a tap in an article frame, which the page itself
    // does not count as its own user gesture.
    webView.settings.mediaPlaybackRequiresUserGesture = false

    // The window is drawn under the system bars. Older WebViews do not tell
    // the page about them, so the space is taken here.
    val content = activity.findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { v, insets ->
        val b = insets.getInsets(
            WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
        )
        v.setPadding(b.left, b.top, b.right, b.bottom)
        WindowInsetsCompat.CONSUMED
    }
    pinch(webView)
    takeBack(activity, webView)
}

/**
 * The back button asks the page, which knows its own history better than the
 * WebView: that one skips pages opened without a touch. Called again whenever
 * the history changes, because the last handler added wins, and Tauri's own one
 * works with a single window only.
 */
fun takeBack(activity: Activity, webView: WebView) {
    (webView.tag as? OnBackPressedCallback)?.remove()
    val handler = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() = webView.evaluateJavascript("window.goBack ? goBack() : false") {
            if (it != "true") {
                if (activity is Popup) activity.finish() else activity.moveTaskToBack(true)
            }
        }
    }
    webView.tag = handler
    (activity as ComponentActivity).onBackPressedDispatcher.addCallback(activity, handler)
}

/** Two fingers may rest on different articles, and then no article sees both. */
@SuppressLint("ClickableViewAccessibility")
private fun pinch(webView: WebView) {
    var taken = false
    val detector = ScaleGestureDetector(webView.context, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
        private var ratio = 1f
        override fun onScaleBegin(d: ScaleGestureDetector): Boolean {
            ratio = 1f
            taken = true
            webView.evaluateJavascript("window.pinch?.(0)", null)
            return true
        }
        override fun onScale(d: ScaleGestureDetector): Boolean {
            ratio *= d.scaleFactor
            webView.evaluateJavascript("window.pinch?.($ratio)", null)
            return true
        }
    })
    webView.setOnTouchListener { view, e ->
        if (e.actionMasked == MotionEvent.ACTION_DOWN) taken = false
        val before = taken
        detector.onTouchEvent(e)
        if (taken && !before) {
            // The page must not scroll meanwhile.
            val cancel = MotionEvent.obtain(e).apply { action = MotionEvent.ACTION_CANCEL }
            view.onTouchEvent(cancel)
            cancel.recycle()
        }
        taken
    }
}

/**
 * Size and place of the popup. Readers that know the ColorDict interface say
 * themselves where they want it.
 */
fun shape(activity: Activity) {
    val window = activity.window
    val intent = activity.intent
    val screen = activity.resources.displayMetrics
    val dp = screen.density
    if (intent.getBooleanExtra("EXTRA_FULLSCREEN", settings(activity).getBoolean("popupFull", false))) {
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        return
    }
    val margin = (8 * dp).toInt()
    val width = intent.getIntExtra("EXTRA_WIDTH", 0).takeIf { it > 0 } ?: minOf(screen.widthPixels - 2 * margin, (560 * dp).toInt())
    val height = intent.getIntExtra("EXTRA_HEIGHT", 0).takeIf { it > 0 } ?: (screen.heightPixels * 0.62).toInt()
    val gravity = intent.getIntExtra("EXTRA_GRAVITY", 0).takeIf { it != 0 } ?: (Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL)
    val atTop = gravity and Gravity.VERTICAL_GRAVITY_MASK == Gravity.TOP
    val atLeft = gravity and Gravity.HORIZONTAL_GRAVITY_MASK == Gravity.LEFT
    window.setLayout(minOf(width, screen.widthPixels), minOf(height, screen.heightPixels))
    window.attributes = window.attributes.apply {
        this.gravity = gravity
        x = intent.getIntExtra(if (atLeft) "EXTRA_MARGIN_LEFT" else "EXTRA_MARGIN_RIGHT", 0)
        y = intent.getIntExtra(if (atTop) "EXTRA_MARGIN_TOP" else "EXTRA_MARGIN_BOTTOM", margin)
        dimAmount = 0.35f
    }
    window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
    window.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
    activity.setFinishOnTouchOutside(true)
    window.decorView.outlineProvider = object : ViewOutlineProvider() {
        override fun getOutline(view: View, outline: Outline) = outline.setRoundRect(0, 0, view.width, view.height, 24 * dp)
    }
    window.decorView.clipToOutline = true
}
