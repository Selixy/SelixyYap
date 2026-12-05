# `logging.rs`

## `init_to_stderr`

Logs to standard error, for a worker whose standard output is for SelixyYap.

## `init_to_file`

Logs to `path`, for a SelixyYap started without a console, as from Windows'
Explorer. Each start adds to it; one past [`LOG_FILE_SIZE`] starts over.
Falls back to standard output when the file won't open.

## `for_worker`

Where a worker SelixyYap starts writes its logs: SelixyYap's log file, or SelixyYap's
own standard error.
