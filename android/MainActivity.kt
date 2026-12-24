package dev.dioxus.main

import android.app.NativeActivity
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Bundle
import android.util.Base64
import android.view.WindowManager
import java.io.ByteArrayOutputStream

class MainActivity : NativeActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Shrink the native viewport above the IME so focused fields and the
        // composer stay visible while the keyboard is open.
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
    }

    fun openImagePicker() {
        runOnUiThread {
            try {
                val intent = Intent(Intent.ACTION_GET_CONTENT).apply {
                    type = "image/*"
                    addCategory(Intent.CATEGORY_OPENABLE)
                }
                startActivityForResult(Intent.createChooser(intent, "Escolher foto"), REQUEST_PICK_IMAGE)
            } catch (error: Exception) {
                nativeOnImagePickError(error.message ?: "Não foi possível abrir o seletor de imagens.")
            }
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQUEST_PICK_IMAGE) return
        val uri = data?.data
        if (resultCode != RESULT_OK || uri == null) {
            nativeOnImagePickError("Seleção de imagem cancelada.")
            return
        }
        try {
            val jpeg = readCompressedImage(uri)
            if (jpeg == null) {
                nativeOnImagePickError("Não foi possível ler a imagem escolhida.")
            } else {
                nativeOnImagePicked(Base64.encodeToString(jpeg, Base64.NO_WRAP))
            }
        } catch (error: Exception) {
            nativeOnImagePickError(error.message ?: "Não foi possível preparar a imagem.")
        }
    }

    private fun readCompressedImage(uri: Uri): ByteArray? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= 1600) sample *= 2
        val options = BitmapFactory.Options().apply { inSampleSize = sample }
        val decoded = contentResolver.openInputStream(uri)?.use {
            BitmapFactory.decodeStream(it, null, options)
        } ?: return null
        val maxSide = maxOf(decoded.width, decoded.height)
        val bitmap = if (maxSide > 1600) {
            val scale = 1600.0 / maxSide
            Bitmap.createScaledBitmap(
                decoded,
                (decoded.width * scale).toInt().coerceAtLeast(1),
                (decoded.height * scale).toInt().coerceAtLeast(1),
                true,
            )
        } else {
            decoded
        }
        val output = ByteArrayOutputStream()
        bitmap.compress(Bitmap.CompressFormat.JPEG, 85, output)
        if (bitmap !== decoded) bitmap.recycle()
        decoded.recycle()
        return output.toByteArray()
    }

    private external fun nativeOnImagePicked(base64: String)
    private external fun nativeOnImagePickError(message: String)

    companion object {
        private const val REQUEST_PICK_IMAGE = 48071
    }
}
