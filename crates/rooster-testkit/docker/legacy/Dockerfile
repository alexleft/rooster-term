# An OpenSSH server that only offers outdated algorithms, like an old
# network device. rooster-term must refuse it by default and connect when
# legacy algorithms are enabled. Build from crates/rooster-testkit/docker.
FROM alpine:3.25

RUN apk add --no-cache openssh \
    && ssh-keygen -A \
    && adduser -D -s /bin/sh rooster \
    && echo "rooster:rooster" | chpasswd \
    && install -d -o rooster -g rooster -m 700 /home/rooster/.ssh \
    && mkdir -p /etc/ssh/sshd_config.d \
    && printf '%s\n' \
        'PasswordAuthentication yes' 'PerSourcePenalties no' 'MaxStartups 100' \
        'KexAlgorithms diffie-hellman-group14-sha1' \
        'HostKey /etc/ssh/ssh_host_rsa_key' 'HostKeyAlgorithms ssh-rsa' \
        'PubkeyAcceptedAlgorithms +ssh-rsa' \
        'Ciphers aes128-cbc' 'MACs hmac-sha1' \
        > /etc/ssh/sshd_config.d/rooster-test.conf

COPY --chown=rooster:rooster --chmod=600 authorized_keys /home/rooster/.ssh/authorized_keys

EXPOSE 22
CMD ["/usr/sbin/sshd", "-D", "-e"]
