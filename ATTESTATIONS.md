# Procedencia de compilación / Build provenance

La atestación de artefactos de GitHub permite comprobar que un archivo corresponde a una compilación del repositorio y workflow esperados. Esta función requiere un repositorio público para GitHub Free, Pro o Team. No es una firma Authenticode del EXE, no certifica que el software esté libre de errores o malware y no evita los avisos de SmartScreen ni Defender.

## Español

El workflow `.github/workflows/windows.yml` ejecuta **Attest verified build provenance** después de completar las pruebas Rust y Python, compilar, empaquetar y subir los artefactos. Se ejecuta en los pushes de `develop`, `main` y tags de versión, y en ejecuciones manuales; no en pull requests. Los permisos de OIDC y atestación sólo se conceden al job de procedencia. No requiere un certificado propio, ni un token personal almacenado como secret.

Se verifican los checksums de los ZIP y se atestiguan el ZIP binario, el ZIP de fuentes, `SHA256SUMS.txt` y los bytes del `ResonanceTrainer.exe` extraído del ZIP binario, sin ejecutarlo. Cada uno se verifica contra el bundle de atestación. La creación del borrador de release requiere que el build y la atestación pasen. Los tags o releases anteriores no se modifican.

### Validación

1. Confirmar que el repositorio sea público y que Actions esté habilitado.
2. Hacer push a develop y esperar el éxito de los jobs build y attest. La creación de release debe quedar omitida.
3. Descargar el artefacto de ese run y descomprimir el ZIP binario. Desde GitHub CLI actualizado, verificar la procedencia. Usar la referencia real del build. No usar el ZIP de la release anterior para esta prueba.
4. Repetir tras la siguiente release: sustituir el nombre y referencia por el tag real publicado. No recrear ni mover el tag v1.0.0 para esta prueba.

Ejemplo para una compilación de develop con Cargo en 1.0.0, ejecutado desde la carpeta que contiene el ZIP descargado (CMD):

```cmd
gh attestation verify "ResonanceTrainer-v1.0.0-windows-x64.zip" --repo valtanders/ResonanceTrainer --signer-workflow valtanders/ResonanceTrainer/.github/workflows/windows.yml --source-ref refs/heads/develop --deny-self-hosted-runners
```

Para el EXE extraído, ejecutar desde su directorio:

```cmd
gh attestation verify "ResonanceTrainer.exe" --repo valtanders/ResonanceTrainer --signer-workflow valtanders/ResonanceTrainer/.github/workflows/windows.yml --source-ref refs/heads/develop --deny-self-hosted-runners
```

Para un paquete de release, especificar `--source-ref refs/tags/vX.Y.Z` con la versión correspondiente y hacer la comprobación sobre los archivos reales de esa release. Si GitHub CLI requiere autenticación, usar `gh auth login` localmente; no compartir credenciales.

## English

The workflow creates a GitHub build provenance attestation after successful compilation, packaging and checksum verification. It includes the Windows ZIP, corresponding source ZIP, checksum manifest and exact EXE extracted from the package. Provenance is verified against the generated bundle. OIDC and attestation permissions are isolated in the attestation job, which is not run on pull requests. The release draft is gated on successful attestation and build jobs. This does not sign the PE file using Authenticode or establish antivirus safety; existing releases are unchanged.

Verify future release packages using the actual release tag:

```cmd
gh attestation verify "ResonanceTrainer-vX.Y.Z-windows-x64.zip" --repo valtanders/ResonanceTrainer --signer-workflow valtanders/ResonanceTrainer/.github/workflows/windows.yml --source-ref refs/tags/vX.Y.Z --deny-self-hosted-runners
```

Replace X.Y.Z with the actual version. See the official [GitHub documentation on artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) and [gh attestation verify](https://cli.github.com/manual/gh_attestation_verify).
