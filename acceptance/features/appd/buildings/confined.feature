@cloud
Feature: A server's process has only what it needs of its system
  The components of all teams run in one kind of process, workerd. Should one of them ever get out of
  the place it is kept in, it is in that process, and could do what the process can. So the process
  can do little: it reads its own files, writes to one directory, starts no other program, and has no
  system call that it does not make itself. It cannot give itself any of it back.

  # Its container has a place for files that anybody may write to, every right there is, and no limits of its own on
  # system calls: what is refused is refused by how the process was started.
  @asvs:15.2.5
  Scenario: What a server does not need is refused, whoever it runs as and whatever its container allows
    Given the confined command with the following properties:
      | command | docker run --rm --user 0 --tmpfs /tmp --security-opt seccomp=unconfined --cap-add ALL --entrypoint appd-confined appd |
    When the confined command is run with '--read /app --try'
    Then the confined command's output has the following properties:
      | $['raw socket']                  | refused |
      | $['kernel socket']               | refused |
      | $['namespace']                   | refused |
      | $['debug another process']       | refused |
      | $['mount']                       | refused |
      | $['load into the kernel']        | refused |
      | $['io_uring']                    | refused |
      | $["another's memory"]            | refused |
      | $['read /etc/passwd']            | refused |
      | $['list /']                      | refused |
      | $['write to /tmp']               | refused |
      | $['start a shell']               | refused |
      | $['start a program from memory'] | refused |

  # (Of the two filters one is the container's, which any program there has.)
  @asvs:15.2.5
  Scenario: The servers of the cloud run that way, as nobody in particular
    Given the server command with the following properties:
      | command | docker compose -f acceptance/cloud/compose.yaml exec -T appd-east-a |
      | dir     | ..                                                                  |
    When the server command is run with 'sh -c "cat /proc/$(pidof workerd)/status"'
    Then the server command's output has a line matching '^Uid:\s+10001\s+10001\s+10001\s+10001$'
    And the server command's output has a line matching '^CapEff:\s+0{16}$'
    And the server command's output has a line matching '^NoNewPrivs:\s+1$'
    And the server command's output has a line matching '^Seccomp_filters:\s+2$'
