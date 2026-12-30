#!/bin/bash
# First hour of a new Debian or Ubuntu server: a user with an SSH key, no passwords, a firewall, automatic
# security updates and Docker. Run as root, once:
#
#   bash harden.sh deploy "ssh-ed25519 AAAA... you@laptop"
#
# Keep this session open and try the new user in another window before closing it.
set -euo pipefail

user=${1:?user name}
key=${2:?public SSH key}
[[ $EUID -eq 0 ]] || { echo 'Run as root'; exit 1; }
[[ $key == ssh-ed25519\ * || $key == sk-ssh-ed25519* ]] || { echo 'Use an ed25519 public key: ssh-keygen -t ed25519'; exit 1; }

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get -y upgrade
apt-get install -y ca-certificates curl fail2ban git sudo ufw unattended-upgrades

id "$user" &>/dev/null || adduser --disabled-password --gecos '' "$user"
install -d -m 700 -o "$user" -g "$user" "/home/$user/.ssh"
touch "/home/$user/.ssh/authorized_keys"
grep -qxF "$key" "/home/$user/.ssh/authorized_keys" || echo "$key" >> "/home/$user/.ssh/authorized_keys"
chown "$user:$user" "/home/$user/.ssh/authorized_keys"
chmod 600 "/home/$user/.ssh/authorized_keys"
echo "$user ALL=(ALL) NOPASSWD:ALL" > "/etc/sudoers.d/$user"
chmod 440 "/etc/sudoers.d/$user"
visudo -cf "/etc/sudoers.d/$user"

cat > /etc/ssh/sshd_config.d/00-hardening.conf <<EOF
PermitRootLogin no
PasswordAuthentication no
KbdInteractiveAuthentication no
AllowUsers $user
MaxAuthTries 3
X11Forwarding no
EOF
sshd -t
systemctl reload ssh

ufw default deny incoming
ufw default allow outgoing
ufw limit OpenSSH
ufw allow 80/tcp
ufw allow 443
ufw --force enable

cat > /etc/apt/apt.conf.d/20auto-upgrades <<'EOF'
APT::Periodic::Update-Package-Lists "1";
APT::Periodic::Unattended-Upgrade "1";
EOF
systemctl enable --now fail2ban unattended-upgrades

if ! command -v docker >/dev/null; then
  . /etc/os-release
  install -m 0755 -d /etc/apt/keyrings
  curl -fsSL "https://download.docker.com/linux/$ID/gpg" -o /etc/apt/keyrings/docker.asc
  chmod a+r /etc/apt/keyrings/docker.asc
  echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/$ID $VERSION_CODENAME stable" \
    > /etc/apt/sources.list.d/docker.list
  apt-get update
  apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
fi
# Ports published by Docker skip the firewall. By default they now listen only on this machine;
# what must be public says so in its compose file: "0.0.0.0:443:443".
if [[ ! -e /etc/docker/daemon.json ]]; then
  cat > /etc/docker/daemon.json <<'EOF'
{
  "ip": "127.0.0.1",
  "live-restore": true,
  "log-driver": "json-file",
  "log-opts": { "max-size": "10m", "max-file": "5" }
}
EOF
  systemctl restart docker
fi

echo
echo "Done. In another window: ssh $user@<this server>. Close this one only if it works."
