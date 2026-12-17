# Third-party codecs

Reserved for upstream audio/image codec implementations.

No codec is currently vendored. The OS uses build-time conversion
(`tools/gen_assets.py`) to turn images into a compact indexed-colour texture
format, so no in-guest image decoder is required. The audio service uses a null
sink and does not decode MP3 in the guest.
