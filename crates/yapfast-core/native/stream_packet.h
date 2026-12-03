#ifndef YAPFAST_STREAM_PACKET_H
#define YAPFAST_STREAM_PACKET_H

#include <limits.h>
#include <string.h>

#include "libavcodec/avcodec.h"
#include "libavutil/buffer.h"

/* FFmpeg can retain the packet by reference. Refill its buffer only when
 * the caller owns the last reference, and zero the decoder's read padding. */
static int yapfast_fill_stream_packet(AVPacket *packet, const unsigned char *data,
                                     size_t size) {
  if (!size || size > INT_MAX - AV_INPUT_BUFFER_PADDING_SIZE) return -1;
  const size_t needed = size + AV_INPUT_BUFFER_PADDING_SIZE;
  if (!packet->buf || (size_t)packet->buf->size < needed ||
      !av_buffer_is_writable(packet->buf)) {
    AVBufferRef *buffer = av_buffer_alloc(needed);
    if (!buffer) return -1;
    av_buffer_unref(&packet->buf);
    packet->buf = buffer;
  }
  packet->data = packet->buf->data;
  packet->size = (int)size;
  memcpy(packet->data, data, size);
  memset(packet->data + size, 0, AV_INPUT_BUFFER_PADDING_SIZE);
  return 0;
}

#endif
