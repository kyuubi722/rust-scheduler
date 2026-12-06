# scheduler

Calls HTTP endpoints on a fixed interval. Jobs live in `src/jobs.json` (built into the binary, so rebuild after editing):

```json
{ "name": "ping", "url": "https://example.com", "method": "GET", "every_hours": 1,
  "headers": { "X-Token": "abc" }, "payload": { "optional": "POST body" } }
```

```sh
docker build -t scheduler .
docker run -d --init --restart unless-stopped --name scheduler scheduler
```
