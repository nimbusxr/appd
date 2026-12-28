package us.nimbusxr.appd

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * A file for what is secret. It is in no backup, whatever the app says about its own, and sealed with a key that is in this device's
 * Keystore and cannot leave it: no other app can open it, and a copy of it is of no use elsewhere. What does not work is thrown.
 */
internal class Sealed(context: Context, name: String, private val key: String) {
    private val file = File(context.noBackupFilesDir, name)
    private val held get() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.getKey(key, null) as SecretKey?
    private fun cipher(mode: Int, with: SecretKey, iv: GCMParameterSpec? = null) = Cipher.getInstance("AES/GCM/NoPadding").apply { init(mode, with, iv) }

    /** null where there is none, or nothing that could open it any more. */
    fun read(): ByteArray? {
        if (!file.exists()) return null
        val sealed = file.readBytes()
        return cipher(Cipher.DECRYPT_MODE, held ?: return null, GCMParameterSpec(128, sealed, 0, 12)).doFinal(sealed, 12, sealed.size - 12)
    }

    fun write(secret: ByteArray) {
        val with = held ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(KeyGenParameterSpec.Builder(key, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT).setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
            generateKey()
        }
        val cipher = cipher(Cipher.ENCRYPT_MODE, with)
        // Written beside it first: half of it is nothing.
        val part = File(file.path + ".part").apply { writeBytes(cipher.iv + cipher.doFinal(secret)) }
        check(part.renameTo(file)) { "${file.name} could not be written" }
    }
}
