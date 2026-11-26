# Dropbear SSH server for interoperability tests. Build from
# crates/rooster-testkit/docker. Test-only credentials: rooster/rooster.
FROM alpine:3.24

RUN apk add --no-cache dropbear \
    && mkdir -p /etc/dropbear \
    && adduser -D -s /bin/sh rooster \
    && echo "rooster:rooster" | chpasswd \
    && install -d -o rooster -g rooster -m 700 /home/rooster/.ssh

COPY --chown=rooster:rooster --chmod=600 authorized_keys /home/rooster/.ssh/authorized_keys

EXPOSE 22
# -F foreground, -E log to stderr, -R generate host keys on demand.
CMD ["dropbear", "-F", "-E", "-R", "-p", "22"]
