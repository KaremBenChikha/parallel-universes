# One static binary and nothing else. Built by build.sh.
FROM scratch
COPY build/engine /engine
USER 1000:1000
ENTRYPOINT ["/engine"]
