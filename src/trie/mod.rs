use std::collections::HashMap;

struct Node<T> {
    children: HashMap<String, Node<T>>,
    static_segment: Option<String>,
    dynamic_segment: Option<Box<Node<T>>>,
    value: Option<T>,
}

impl<T> Node<T> {
    fn empty() -> Self {
        Node::<T> {
            children: HashMap::new(),
            static_segment: None,
            dynamic_segment: None,
            value: None,
        }
    }

    fn with_static_segment(segment: String) -> Self {
        Node::<T> {
            children: HashMap::new(),
            static_segment: Some(segment),
            dynamic_segment: None,
            value: None,
        }
    }
}

pub struct SegmentTrie<T> {
    root: Node<T>,
}

impl<T> SegmentTrie<T> {
    pub fn new() -> Self {
        return SegmentTrie {
            root: Node::empty(),
        };
    }

    pub fn insert(self: &mut Self, key: &str, value: T) {
        assert_ne!(key.len(), 0, "path can not be empty string");
        let segments = key.split("/");
        let mut current_node = &mut self.root;
        for segment in segments {
            let segment_key = String::from(segment);
            if let None = current_node.children.get(segment) {
                if Self::is_dynamic_segment(segment) {
                    current_node = Self::insert_dynamic_segment(current_node, segment_key);
                    continue;
                }
                current_node
                    .children
                    .insert(segment_key.clone(), Node::with_static_segment(segment_key));
            }
            current_node = current_node.children.get_mut(segment).unwrap();
        }
        current_node.value = Some(value);
    }

    fn insert_dynamic_segment(node: &mut Node<T>, segment: String) -> &mut Node<T> {
        if node.dynamic_segment.is_none() {
            node.dynamic_segment = Some(Box::new(Node::with_static_segment(segment)));
        }
        node.dynamic_segment.as_mut().unwrap()
    }

    pub fn retrieve_value(self: &Self, key: &str) -> &Option<T> {
        let segments = key.split("/");
        let mut current_node = &self.root;

        for segment in segments {
            if current_node.children.contains_key(segment) {
                current_node = current_node.children.get(segment).unwrap();
                continue;
            }

            if let Some(dynamic_segment) = &current_node.dynamic_segment {
                current_node = &dynamic_segment;
                continue;
            }
            return &None;
        }

        &current_node.value
    }

    fn is_dynamic_segment(key: &str) -> bool {
        key.len() > 0 && key.as_bytes()[0] == ':' as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_dynamic_segment_test() {
        let mut trie = SegmentTrie::<u32>::new();
        assert!(SegmentTrie::<u32>::is_dynamic_segment(":name"));
        trie.insert("/test/some/value", 10);
    }

    #[test]
    fn insert_static_path() {
        let mut trie = SegmentTrie::<u32>::new();
        trie.insert("/test/some/value", 10);
        let mut retrieved_handler = trie.retrieve_value("/test/some/value");
        assert_eq!(10, retrieved_handler.unwrap());

        trie.insert("/test", 20);
        retrieved_handler = trie.retrieve_value("/test");
        assert_eq!(20, retrieved_handler.unwrap());

        trie.insert("/value/is/here", 30);
        retrieved_handler = trie.retrieve_value("/value/is/here");
        assert_eq!(30, retrieved_handler.unwrap());

        trie.insert("/test/some/value/boi", 40);
        retrieved_handler = trie.retrieve_value("/test/some/value/boi");
        assert_eq!(40, retrieved_handler.unwrap());

        trie.insert("/", 42);
        retrieved_handler = trie.retrieve_value("/");
        assert_eq!(42, retrieved_handler.unwrap());
    }

    #[test]
    fn insert_dynamic_path() {
        let mut trie = SegmentTrie::<u32>::new();

        trie.insert("/user/:name/credentials", 10);
        let mut retrieved_handler = trie.retrieve_value("/user/pepik/credentials");
        assert_eq!(10, retrieved_handler.unwrap());

        trie.insert("/user/:name/address", 20);
        retrieved_handler = trie.retrieve_value("/user/pepik/address");
        assert_eq!(20, retrieved_handler.unwrap());

        //static overshadows dynamic handlers
        trie.insert("/user/pepik/address", 30);
        retrieved_handler = trie.retrieve_value("/user/pepik/address");
        assert_eq!(30, retrieved_handler.unwrap());

        trie.insert("/family/:name/:garden", 2);
        trie.insert("/family/:name", 1);
        retrieved_handler = trie.retrieve_value("/family/albertovi");
        assert_eq!(1, retrieved_handler.unwrap());
        retrieved_handler = trie.retrieve_value("/family/albertovi/zahradka");
        assert_eq!(2, retrieved_handler.unwrap());
    }
}
