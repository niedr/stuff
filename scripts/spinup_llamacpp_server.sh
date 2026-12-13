#!/bin/bash

MODEL_PATH=""
HOST_ADRESS="127.0.0.1"
PORT="8080"

# Auswahlmodell
echo "Welches Modell soll geladen werden?"
echo "  1) Qwythos-9B-Claude-Mythos-5-1M-MTP-Q4_K_M.gguf"
echo "  2) Qwythos-9B-Claude-Mythos-5-1M-MTP-Q6_K.gguf"
echo "  3) Qwen4-35B-A3B-UD-IQ4_XS"
echo "  4) Qwen4-35B-A3B-UD-Q5_K_M"
read -rp "Auswahl [1-4]: " MODEL_CHOICE

case $MODEL_CHOICE in
    1) MODEL_PATH="$HOME/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/Qwythos-9B-Claude-Mythos-5-1M-MTP-Q4_K_M.gguf" ;;
    2) MODEL_PATH="$HOME/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/Qwythos-9B-Claude-Mythos-5-1M-MTP-Q6_K.gguf" ;;
    3) MODEL_PATH="$HOME/.cache/huggingface/hub/models--unsloth--Qwen4-35B-A3B-GGUF/snapshots/400b9113d44de8dfb8541a690aebbeaf8f597d3b/UD-IQ4_XS/Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf" ;;
    4) MODEL_PATH="$HOME/.cache/huggingface/hub/models--unsloth--Qwen4-35B-A3B-GGUF/snapshots/400b9113d44de8dfb8541a690aebbeaf8f597d3b/UD-Q5_K_M/Qwen4-35B-A3B-UD-Q5_K_M-00001-of-00002.gguf" ;;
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

if [[ $MODEL_CHOICE -eq 1 ]]; then

	llama-server \
		--tools all \
		--spec-type draft-mtp \
		--spec-draft-n-max 6 \
		--mmproj /home/ernie/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/mmproj-Qwythos-9B-Claude-Mythos-5-1M-F16.gguf \
		-c 70096 \
		--jinja  --chat-template-file ~/llama-configs/qwythos_chat_template_patched.jinja \
		--model $MODEL_PATH \
		--host $HOST_ADRESS \
		--ui-mcp-proxy \
		--port $PORT \
		> /dev/null 2>&1 &

elif [[ $MODEL_CHOICE -eq 2 ]]; then

	llama-server \
		--tools all \
		--spec-type draft-mtp \
		--spec-draft-n-max 6 \
		--mmproj /home/ernie/.cache/huggingface/hub/models--empero-ai--Qwythos-9B-Claude-Mythos-5-1M-GGUF/snapshots/a7ab0f6ee807c165e8374e4906773ca39f5fdff3/mmproj-Qwythos-9B-Claude-Mythos-5-1M-F16.gguf \
		-c 70096 \
		--jinja  --chat-template-file ~/llama-configs/qwythos_chat_template_patched.jinja \
		--model $MODEL_PATH \
		--host $HOST_ADRESS \
		--ui-mcp-proxy \
		--port $PORT \
		> /dev/null 2>&1 &
	
elif [[ $MODEL_CHOICE -eq 3 ]]; then

	llama-server \
		--model $MODEL_PATH  \
		--mmproj $HOME/.cache/huggingface/hub/unsloth/Qwen4-35B-A3B-GGUF/mmproj-BF16.gguf \
		--device CUDA0 \
		-c 70096 \
		-np 1 \
		-fa on \
		--fit off \
		-ngl all \
		--n-cpu-moe 16 \
		--load-mode mmap  \
		--lazy-mode on \
		-ot per_layer_token_embd=CPU \
		--temp 1.0 \
		--top-p 0.95 \
		--top-k 20 \
		--min-p 0.0 \
		--host $HOST_ADRESS \
		--port $PORT \
		> /dev/null 2>&1 &

elif [[ $MODEL_CHOICE -eq 4 ]]; then

	llama-server \
		--model $MODEL_PATH  \
		--mmproj $HOME/.cache/huggingface/hub/unsloth/Qwen4-35B-A3B-GGUF/mmproj-BF16.gguf \
		--device CUDA0 \
		-c 70096 \
		-np 1 \
		-fa on \
		--fit off \
		-ngl all \
		--n-cpu-moe 16 \
		--load-mode mmap  \
		--lazy-mode on \
		-ot per_layer_token_embd=CPU \
		--temp 1.0 \
		--top-p 0.95 \
		--top-k 20 \
		--min-p 0.0 \
		--host $HOST_ADRESS \
		--port $PORT \
		
   # > ~/llama-server.log 2>&1 &
    > /dev/null 2>&1 &

else
	echo "sth is wrong!"
fi
 
 
