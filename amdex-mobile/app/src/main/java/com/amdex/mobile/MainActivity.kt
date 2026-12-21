package com.amdex.mobile

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

class MainActivity : AppCompatActivity() {
    private lateinit var root: FrameLayout
    private lateinit var uiWeb: WebView
    private lateinit var accountBar: LinearLayout
    private lateinit var accountTitle: TextView
    private lateinit var progress: ProgressBar
    private var accountWeb: WebView? = null
    private val accountViews = mutableMapOf<String, WebView>()

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this)
        root.setBackgroundColor(Color.parseColor("#FFFDF9"))
        setContentView(root)

        uiWeb = WebView(this)
        uiWeb.settings.javaScriptEnabled = true
        uiWeb.settings.domStorageEnabled = true
        uiWeb.setLayerType(View.LAYER_TYPE_HARDWARE, null)
        uiWeb.webViewClient = WebViewClient()
        uiWeb.webChromeClient = WebChromeClient()
        uiWeb.addJavascriptInterface(Bridge(this), "AmdexNative")
        root.addView(uiWeb, FrameLayout.LayoutParams(-1, -1))
        uiWeb.loadUrl("file:///android_asset/www/index.html")

        buildAccountBar()
    }

    private fun buildAccountBar() {
        accountBar = LinearLayout(this)
        accountBar.orientation = LinearLayout.HORIZONTAL
        accountBar.gravity = Gravity.CENTER_VERTICAL
        val bg = GradientDrawable(
            GradientDrawable.Orientation.LEFT_RIGHT,
            intArrayOf(Color.parseColor("#6366F1"), Color.parseColor("#A855F7"), Color.parseColor("#EC4899"))
        )
        accountBar.background = bg
        accountBar.setPadding(24, 18, 24, 18)
        accountBar.visibility = View.GONE

        val back = TextView(this)
        back.text = "←  Accounts"
        back.setTextColor(Color.WHITE)
        back.textSize = 16f
        back.typeface = Typeface.DEFAULT_BOLD
        back.setPadding(10, 8, 18, 8)
        back.setOnClickListener { closeAccount() }
        accountBar.addView(back)

        accountTitle = TextView(this)
        accountTitle.setTextColor(Color.WHITE)
        accountTitle.textSize = 16f
        accountTitle.typeface = Typeface.DEFAULT_BOLD
        accountTitle.gravity = Gravity.CENTER
        accountBar.addView(accountTitle, LinearLayout.LayoutParams(0, -2, 1f))

        val reload = TextView(this)
        reload.text = "⟳"
        reload.setTextColor(Color.WHITE)
        reload.textSize = 22f
        reload.setPadding(18, 4, 10, 4)
        reload.setOnClickListener { accountWeb?.reload() }
        accountBar.addView(reload)

        root.addView(
            accountBar,
            FrameLayout.LayoutParams(-1, -2).apply { gravity = Gravity.TOP }
        )

        progress = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal)
        progress.max = 100
        progress.visibility = View.GONE
        root.addView(
            progress,
            FrameLayout.LayoutParams(-1, 10).apply { gravity = Gravity.TOP; topMargin = 118 }
        )
    }

    @SuppressLint("SetJavaScriptEnabled")
    fun openAccount(id: String, url: String, title: String) {
        runOnUiThread {
            // Keep only one account screen alive: destroy the others (logins stay saved in their profiles).
            val keep = accountViews[id]
            for ((k, v) in accountViews) {
                if (k != id) { root.removeView(v); v.destroy() }
            }
            accountViews.clear()
            if (keep != null) accountViews[id] = keep
            var wv = accountViews[id]
            if (wv == null) {
                wv = WebView(this)
                if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
                    try { WebViewCompat.setProfile(wv, "amdex_$id") } catch (_: Exception) {}
                }
                wv.settings.javaScriptEnabled = true
                wv.settings.domStorageEnabled = true
                wv.settings.databaseEnabled = true
                wv.settings.cacheMode = android.webkit.WebSettings.LOAD_DEFAULT
                wv.settings.mediaPlaybackRequiresUserGesture = false
                wv.settings.loadsImagesAutomatically = true
                wv.setLayerType(View.LAYER_TYPE_HARDWARE, null)
                try { wv.setRendererPriorityPolicy(WebView.RENDERER_PRIORITY_IMPORTANT, true) } catch (_: Exception) {}
                wv.settings.userAgentString =
                    "Mozilla/5.0 (Linux; Android 13; SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36"
                wv.webViewClient = WebViewClient()
                wv.webChromeClient = object : WebChromeClient() {
                    override fun onProgressChanged(view: WebView?, newProgress: Int) {
                        progress.progress = newProgress
                        progress.visibility = if (newProgress in 1..99) View.VISIBLE else View.GONE
                    }
                }
                val lp = FrameLayout.LayoutParams(-1, -1)
                lp.topMargin = 118
                root.addView(wv, lp)
                accountViews[id] = wv
                wv.loadUrl(url)
            }
            accountWeb = wv
            wv.visibility = View.VISIBLE
            accountTitle.text = title
            accountBar.visibility = View.VISIBLE
            accountBar.bringToFront()
            progress.bringToFront()
        }
    }

    fun closeAccount() {
        runOnUiThread {
            accountWeb?.visibility = View.GONE
            accountWeb = null
            accountBar.visibility = View.GONE
            progress.visibility = View.GONE
            uiWeb.bringToFront()
            uiWeb.evaluateJavascript("window.amdexOnAccountClosed && window.amdexOnAccountClosed()", null)
        }
    }

    fun deleteAccountData(id: String) {
        runOnUiThread {
            accountViews.remove(id)?.let { wv ->
                root.removeView(wv)
                wv.destroy()
            }
            if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
                try {
                    androidx.webkit.ProfileStore.getInstance().getProfile("amdex_$id")?.let { p ->
                        p.cookieManager.removeAllCookies(null)
                        p.webStorage.deleteAllData()
                    }
                } catch (_: Exception) {}
            }
        }
    }

    override fun onBackPressed() {
        val wv = accountWeb
        if (wv != null && wv.visibility == View.VISIBLE) {
            if (wv.canGoBack()) wv.goBack() else closeAccount()
        } else if (uiWeb.canGoBack()) {
            uiWeb.goBack()
        } else {
            super.onBackPressed()
        }
    }

    inner class Bridge(private val ctx: Context) {
        private val prefs = ctx.getSharedPreferences("amdex_mobile", Context.MODE_PRIVATE)

        @JavascriptInterface
        fun openAccount(id: String, url: String, title: String) =
            this@MainActivity.openAccount(id, url, title)

        @JavascriptInterface
        fun closeAccount() = this@MainActivity.closeAccount()

        @JavascriptInterface
        fun deleteAccountData(id: String) = this@MainActivity.deleteAccountData(id)

        @JavascriptInterface
        fun saveData(key: String, value: String) {
            prefs.edit().putString(key, value).apply()
        }

        @JavascriptInterface
        fun loadData(key: String): String = prefs.getString(key, "") ?: ""

        @JavascriptInterface
        fun profilesSupported(): Boolean =
            WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)
    }
}
