use bevy::prelude::Component;
use std::collections::VecDeque;

/// テキスト編集操作の種類
#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    /// テキストの挿入
    Insert {
        /// 挿入位置の文字インデックス
        pos: usize,
        /// 挿入されたテキスト
        text: String,
    },
    /// テキストの削除
    Delete {
        /// 削除開始位置の文字インデックス
        pos: usize,
        /// 削除されたテキスト
        text: String,
    },
    /// テキストの置換
    Replace {
        /// 置換開始位置の文字インデックス
        pos: usize,
        /// 削除されたテキスト
        old_text: String,
        /// 挿入されたテキスト
        new_text: String,
    },
}

impl Operation {
    /// 操作を逆転させる（Undo用）
    pub fn reverse(&self) -> Operation {
        match self {
            Operation::Insert { pos, text } => Operation::Delete {
                pos: *pos,
                text: text.clone(),
            },
            Operation::Delete { pos, text } => Operation::Insert {
                pos: *pos,
                text: text.clone(),
            },
            Operation::Replace {
                pos,
                old_text,
                new_text,
            } => Operation::Replace {
                pos: *pos,
                old_text: new_text.clone(),
                new_text: old_text.clone(),
            },
        }
    }
}

/// Undo/Redoヒストリーを管理する構造体
#[derive(Debug, Clone, Component)]
pub struct History {
    /// 操作履歴（リングバッファ）
    operations: VecDeque<Operation>,
    /// 現在位置（次にRedoされる操作のインデックス）
    current: usize,
    /// 最大履歴数
    max_size: usize,
}

impl History {
    /// デフォルトの最大履歴数
    pub const DEFAULT_MAX_SIZE: usize = 64;

    /// 新しいHistoryを作成
    pub fn new() -> Self {
        Self::with_max_size(Self::DEFAULT_MAX_SIZE)
    }

    /// 指定した最大履歴数でHistoryを作成
    pub fn with_max_size(max_size: usize) -> Self {
        Self {
            operations: VecDeque::with_capacity(max_size),
            current: 0,
            max_size,
        }
    }

    /// 操作を追加
    pub fn push(&mut self, operation: Operation) {
        // 現在位置以降の操作を削除（新しい操作を開始）
        self.operations.truncate(self.current);

        // 新しい操作を追加
        self.operations.push_back(operation);

        // 最大サイズを超えた場合は古い操作を削除
        if self.operations.len() > self.max_size {
            self.operations.pop_front();
        } else {
            self.current += 1;
        }
    }

    /// Undo操作を取得
    pub fn undo(&mut self) -> Option<Operation> {
        if self.current == 0 {
            return None;
        }

        self.current -= 1;
        self.operations.get(self.current).map(|op| op.reverse())
    }

    /// Redo操作を取得
    pub fn redo(&mut self) -> Option<Operation> {
        if self.current >= self.operations.len() {
            return None;
        }

        let operation = self.operations.get(self.current).cloned();
        self.current += 1;
        operation
    }

    /// Undoが可能かどうか
    pub fn can_undo(&self) -> bool {
        self.current > 0
    }

    /// Redoが可能かどうか
    pub fn can_redo(&self) -> bool {
        self.current < self.operations.len()
    }

    /// 履歴をクリア
    pub fn clear(&mut self) {
        self.operations.clear();
        self.current = 0;
    }

    /// 現在の履歴数を取得
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// 履歴が空かどうか
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

/// 連続する同種の操作をマージするためのヘルパー
pub struct OperationMerger {
    last_operation: Option<(Operation, std::time::Instant)>,
    merge_timeout: std::time::Duration,
}

impl OperationMerger {
    /// 新しいOperationMergerを作成
    pub fn new() -> Self {
        Self {
            last_operation: None,
            merge_timeout: std::time::Duration::from_millis(500),
        }
    }

    /// 操作をマージ可能かチェックし、マージするか新しい操作を返す
    pub fn try_merge(&mut self, new_op: Operation) -> Option<Operation> {
        let now = std::time::Instant::now();

        if let Some((last_op, last_time)) = &self.last_operation {
            // タイムアウトチェック
            if now.duration_since(*last_time) > self.merge_timeout {
                self.last_operation = Some((new_op.clone(), now));
                return Some(new_op);
            }

            // マージ可能かチェック
            match (last_op, &new_op) {
                // 連続する挿入操作
                (
                    Operation::Insert {
                        pos: last_pos,
                        text: last_text,
                    },
                    Operation::Insert {
                        pos: new_pos,
                        text: new_text,
                    },
                ) if *new_pos == last_pos + last_text.chars().count() => {
                    let merged = Operation::Insert {
                        pos: *last_pos,
                        text: format!("{}{}", last_text, new_text),
                    };
                    self.last_operation = Some((merged.clone(), now));
                    return None; // マージしたのでNoneを返す
                }
                // 連続する削除操作（バックスペース）
                (
                    Operation::Delete {
                        pos: last_pos,
                        text: last_text,
                    },
                    Operation::Delete {
                        pos: new_pos,
                        text: new_text,
                    },
                ) if *new_pos + new_text.chars().count() == *last_pos => {
                    let merged = Operation::Delete {
                        pos: *new_pos,
                        text: format!("{}{}", new_text, last_text),
                    };
                    self.last_operation = Some((merged.clone(), now));
                    return None; // マージしたのでNoneを返す
                }
                _ => {
                    // マージできない場合は新しい操作として登録
                    self.last_operation = Some((new_op.clone(), now));
                    return Some(new_op);
                }
            }
        } else {
            // 最初の操作
            self.last_operation = Some((new_op.clone(), now));
            return Some(new_op);
        }
    }

    /// 保留中の操作を取得してクリア
    pub fn flush(&mut self) -> Option<Operation> {
        self.last_operation.take().map(|(op, _)| op)
    }
}

impl Default for OperationMerger {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_undo_redo() {
        let mut history = History::new();

        // 操作を追加
        history.push(Operation::Insert {
            pos: 0,
            text: "Hello".to_string(),
        });
        history.push(Operation::Insert {
            pos: 5,
            text: " World".to_string(),
        });

        // Undo
        let undo_op = history.undo().unwrap();
        assert_eq!(
            undo_op,
            Operation::Delete {
                pos: 5,
                text: " World".to_string(),
            }
        );

        // Redo
        let redo_op = history.redo().unwrap();
        assert_eq!(
            redo_op,
            Operation::Insert {
                pos: 5,
                text: " World".to_string(),
            }
        );
    }

    #[test]
    fn test_operation_merger() {
        let mut merger = OperationMerger::new();

        // 最初の操作
        let op1 = Operation::Insert {
            pos: 0,
            text: "H".to_string(),
        };
        assert!(merger.try_merge(op1).is_some());

        // 連続する挿入はマージされる
        let op2 = Operation::Insert {
            pos: 1,
            text: "e".to_string(),
        };
        assert!(merger.try_merge(op2).is_none());

        // 結果を取得
        let merged = merger.flush().unwrap();
        assert_eq!(
            merged,
            Operation::Insert {
                pos: 0,
                text: "He".to_string(),
            }
        );
    }
}
