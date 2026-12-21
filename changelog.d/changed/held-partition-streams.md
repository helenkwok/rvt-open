- **Native record walks reuse prepared partition streams.** When a walk
  needs the framing between gzip members, rvt-open keeps the stream with
  its checksum pages stripped alongside the inflated data. Later walks
  can reuse those bytes until the reader releases the partition. Both
  buffers count toward the same memory budget.
