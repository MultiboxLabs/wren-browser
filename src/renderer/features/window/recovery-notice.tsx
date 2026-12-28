// What the window says while its spaces and pins are not as the user left them
// (recovery.rs in the app), at its bottom right, where no toast comes: that
// nothing in this run is kept, for as long as it lasts, or that a backup was
// restored, until the user has read it.

import { CircleAlert, History } from "lucide-react";
import { useEffect, useState } from "react";
import { Glyph } from "@/components/ui/glyph";
import { Toast } from "@/components/ui/toast/toast";
import { follow, hasApp, recovery, type RecoveryNotice } from "@/ipc";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { ago } from "@/utils/ago";

const dismiss = () => void recovery.dismiss().catch(logFailure);

export function RecoveryNoticeToast() {
  const [notice, setNotice] = useState<RecoveryNotice | null>(null);
  useEffect(() => {
    if (!hasApp) return;
    return follow(() => recovery.notice(), recovery.onNoticeChanged, setNotice);
  }, []);
  return <Toast className="fixed right-4.5 bottom-4.5 z-30" toast={notice && contentOf(notice)} />;
}

function contentOf(notice: RecoveryNotice) {
  if (notice.kind === "temporary")
    return {
      key: notice.kind,
      text: strings.recovery.notice.temporary,
      icon: <Glyph icon={CircleAlert} size={16} weight="medium" />
    };
  return {
    key: notice.kind,
    text: strings.recovery.notice.restored({ when: ago(notice.taken, Date.now()) }),
    icon: <Glyph icon={History} size={16} weight="medium" />,
    action: { label: strings.recovery.notice.done, onPress: dismiss }
  };
}
