<script setup lang="ts">
  const props = defineProps<{
    timestamp: number,
  }>();

  let timestamp_string = "";
  const date = new Date(props.timestamp * 1000);
  const today = new Date();
  const yesterday = new Date(today);
  yesterday.setDate(yesterday.getDate() - 1);

  // If this message was not sent today, prepend a date to the datetime
  if (!(date.getDate() == today.getDate() && date.getMonth() == today.getMonth() && date.getFullYear() == today.getFullYear())) {
    if (date.getFullYear() == yesterday.getFullYear() && date.getMonth() == yesterday.getMonth() && date.getDate() == yesterday.getDate()) {
      // The message was sent yesterday, so just say "Yesterday"
      timestamp_string += "Yesterday at"
    }
    else if(date.getFullYear() == today.getFullYear()) {
      // If the message is from this year, omit the year portion of the date stamp
      timestamp_string += date.toLocaleDateString("en-US", { month: "numeric", day: "numeric" });
    }
    else {
      // Older messages get the full date stamp
      timestamp_string += date.toLocaleDateString("en-US");
    }
  }

  if (timestamp_string.length != 0) {
    timestamp_string += " ";
  }
  timestamp_string += date.toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit"});
</script>

<template>
  <span class="timestamp">{{ timestamp_string }}</span>
</template>

<style>
  .timestamp {
    font-size: var(--tiny-text-size);
    color: var(--dark-color-text);
  }
</style>
