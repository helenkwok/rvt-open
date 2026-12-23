- **A stream that stops for a decompression bomb or a lack of memory says
  so, even after a member was skipped for the member size cap.** With that
  opt-in cap set, the earlier skip used to be the only limit reported, so
  the read returned the bytes before the stop as a shorter stream instead
  of an error.
