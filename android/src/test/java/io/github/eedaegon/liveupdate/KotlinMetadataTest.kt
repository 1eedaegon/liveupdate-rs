package io.github.eedaegon.liveupdate

import org.junit.Assert.assertEquals
import org.junit.Test

class KotlinMetadataTest {
    // LU-COMPAT-8
    @Test
    fun theAarsClassesCarryMetadataThatKotlin22Reads() {
        // A host's messaging service calls this class. A Kotlin compiler reads the metadata of its own version
        // or the next one, so a host on Kotlin 2.2 compiles against classes of metadata 2.2 or 2.3.
        val metadata = LiveUpdatePush::class.java.getAnnotation(Metadata::class.java)
        assertEquals(listOf(2, 2), metadata.metadataVersion.take(2))
    }
}
