#!/bin/bash

MODEL_PATH=""
HOST_ADRESS="127.0.0.1"

# Auswahlmodell
echo "Welches Modell soll serviert werden?"
read -p "1) Qwythos-9B-Claude-Mythos-5-1M-MTP-Q4_K_M.gguf
       2) Qwythos-9B-Claude-Mythos-5-1M-MTP-Q6_K.gguf
       3) <Zukunft>" MODEL_CHOICE

case $MODEL_CHOICE in
    1) MODEL_PATH="/home/ernie/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/Qwythos-9B-Claude-Mythos-5-1M-MTP-Q4_K_M.gguf" ;;
    2) MODEL_PATH="/home/ernie/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/Qwythos-9B-Claude-Mythos-5-1M-MTP-Q6_K.gguf" ;;
    3) MODEL_PATH="/path/to/model3.gguf" ;;
    *) echo "Ungültige Auswahl" && exit 1 ;;
esac

echo "Soll der Server von außen erreichbar sein?"
read -p "1) JA
2) NEIN " SERVER_REACHABLE


if [[ "$SERVER_REACHABLE" -eq  "1" ]]; then
	echo "SERVER VON AUSSEN ERREICHBAR"
else
	echo "SERVER VON AUSSEN NICHT ERREICHBAR"
	HOST_ADRESS="127.0.0.1"
fi


llama-server \
	--tools all \
	--spec-type draft-mtp \
	--spec-draft-n-max 6 \
	--mmproj /home/ernie/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/mmproj-Qwythos-9B-Claude-Mythos-5-1M-F16.gguf \
	--jinja  --chat-template-file ~/llama-configs/qwythos_chat_template_patched.jinja \
	--model $MODEL_PATH \
	--host $HOST_ADRESS \
	--ui-mcp-proxy \
	> /dev/null 2>&1 &

